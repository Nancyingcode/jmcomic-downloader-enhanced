use std::{
    cmp::Ordering,
    io::Cursor,
    path::{Path, PathBuf},
};

use eyre::{eyre, OptionExt, WrapErr};
use image::ImageFormat;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::AppHandle;

use crate::{
    extensions::AppHandleExt,
    image_utils::{calculate_block_num, decode_and_restore_img},
    jm_client::IMAGE_DOMAIN,
    types::{ChapterInfo, Comic},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum ChapterPreviewSource {
    Local,
    Online,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChapterPreview {
    pub chapter_id: i64,
    pub chapter_title: String,
    pub source: ChapterPreviewSource,
    pub images: Vec<ChapterPreviewImage>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct ChapterPreviewImage {
    pub index: usize,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct ChapterPreviewImageData {
    pub name: String,
    pub mime: String,
    pub data: Vec<u8>,
    pub source: ChapterPreviewSource,
}

pub async fn get_chapter_preview(
    app: &AppHandle,
    comic: &Comic,
    chapter_id: i64,
) -> eyre::Result<ChapterPreview> {
    let chapter_info = find_chapter_info(comic, chapter_id)?;

    if let Some(chapter_download_dir) = chapter_info.chapter_download_dir.as_ref() {
        if chapter_download_dir.is_dir() {
            match enumerate_local_images(chapter_download_dir) {
                Ok(images) if !images.is_empty() => {
                    return Ok(ChapterPreview {
                        chapter_id,
                        chapter_title: chapter_info.chapter_title,
                        source: ChapterPreviewSource::Local,
                        images,
                    });
                }
                Ok(_) => {}
                Err(err) => {
                    tracing::warn!("读取本地章节预览失败，回退在线预览: {err:?}", err = err);
                }
            }
        }
    }

    let chapter_resp_data = app
        .get_jm_client()
        .get_chapter(chapter_id)
        .await
        .wrap_err("获取在线章节预览信息失败")?;

    let chapter_title = if chapter_resp_data.name.is_empty() {
        chapter_info.chapter_title
    } else {
        chapter_resp_data.name
    };
    let images = chapter_resp_data
        .images
        .into_iter()
        .enumerate()
        .map(|(index, name)| ChapterPreviewImage { index, name })
        .collect();

    Ok(ChapterPreview {
        chapter_id,
        chapter_title,
        source: ChapterPreviewSource::Online,
        images,
    })
}

pub async fn get_chapter_preview_image(
    app: &AppHandle,
    comic: &Comic,
    chapter_id: i64,
    image_index: usize,
    source: ChapterPreviewSource,
) -> eyre::Result<ChapterPreviewImageData> {
    let chapter_info = find_chapter_info(comic, chapter_id)?;

    match source {
        ChapterPreviewSource::Local => {
            get_local_image(&chapter_info, chapter_id, image_index).await
        }
        ChapterPreviewSource::Online => get_online_image(app, chapter_id, image_index).await,
    }
}

async fn get_local_image(
    chapter_info: &ChapterInfo,
    chapter_id: i64,
    image_index: usize,
) -> eyre::Result<ChapterPreviewImageData> {
    let chapter_download_dir = chapter_info
        .chapter_download_dir
        .as_ref()
        .ok_or_eyre(format!(
            "章节ID为`{chapter_id}`的章节没有本地下载目录，无法读取本地预览图片"
        ))?;
    let images = enumerate_local_image_paths(chapter_download_dir).wrap_err(format!(
        "重新枚举本地章节目录`{}`失败",
        chapter_download_dir.display()
    ))?;
    if images.is_empty() {
        return Err(eyre!(
            "本地章节目录`{}`中没有受支持的图片",
            chapter_download_dir.display()
        ));
    }

    let image_path = images.get(image_index).ok_or_eyre(format!(
        "本地预览图片索引`{image_index}`越界，章节共有`{}`张图片",
        images.len()
    ))?;
    let name = image_path
        .file_name()
        .ok_or_eyre(format!("获取图片`{}`的文件名失败", image_path.display()))?
        .to_string_lossy()
        .to_string();
    let mime = mime_from_path(image_path)
        .ok_or_eyre(format!("图片`{}`的格式不受支持", image_path.display()))?;
    let data = tokio::fs::read(image_path)
        .await
        .wrap_err(format!("读取本地预览图片`{}`失败", image_path.display()))?;

    Ok(ChapterPreviewImageData {
        name,
        mime: mime.to_owned(),
        data,
        source: ChapterPreviewSource::Local,
    })
}

async fn get_online_image(
    app: &AppHandle,
    chapter_id: i64,
    image_index: usize,
) -> eyre::Result<ChapterPreviewImageData> {
    let jm_client = app.get_jm_client();
    let (scramble_id, chapter_resp_data) = tokio::try_join!(
        jm_client.get_scramble_id(chapter_id),
        jm_client.get_chapter(chapter_id)
    )
    .wrap_err("获取在线预览图片信息失败")?;

    if chapter_resp_data.images.is_empty() {
        return Err(eyre!("章节ID为`{chapter_id}`的在线章节没有图片"));
    }
    let name = chapter_resp_data
        .images
        .get(image_index)
        .cloned()
        .ok_or_eyre(format!(
            "在线预览图片索引`{image_index}`越界，章节共有`{}`张图片",
            chapter_resp_data.images.len()
        ))?;
    let url = format!("https://{IMAGE_DOMAIN}/media/photos/{chapter_id}/{name}");
    let (src_img_data, src_format) = jm_client
        .get_img_data_and_format(&url)
        .await
        .wrap_err(format!("下载在线预览图片`{url}`失败"))?;

    if src_format == ImageFormat::Gif {
        return Ok(ChapterPreviewImageData {
            name,
            mime: "image/gif".to_owned(),
            data: src_img_data.to_vec(),
            source: ChapterPreviewSource::Online,
        });
    }

    if src_format == ImageFormat::WebP {
        let file_stem = Path::new(&name)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_eyre(format!("获取在线图片`{name}`的无扩展名文件名失败"))?;
        let block_num = calculate_block_num(scramble_id, chapter_id, file_stem);
        let data = tokio::task::spawn_blocking(move || -> eyre::Result<Vec<u8>> {
            let restored_img = decode_and_restore_img(&src_img_data, block_num)?;
            let mut data = Vec::new();
            restored_img
                .write_to(&mut Cursor::new(&mut data), ImageFormat::Png)
                .wrap_err("将还原后的在线预览图片编码为PNG失败")?;
            Ok(data)
        })
        .await
        .wrap_err("等待在线预览图片还原失败")??;

        return Ok(ChapterPreviewImageData {
            name,
            mime: "image/png".to_owned(),
            data,
            source: ChapterPreviewSource::Online,
        });
    }

    let mime = match src_format {
        ImageFormat::Jpeg => "image/jpeg",
        ImageFormat::Png => "image/png",
        _ => {
            return Err(eyre!(
                "在线预览图片`{name}`的实际格式`{src_format:?}`不受支持"
            ));
        }
    };

    Ok(ChapterPreviewImageData {
        name,
        mime: mime.to_owned(),
        data: src_img_data.to_vec(),
        source: ChapterPreviewSource::Online,
    })
}

fn find_chapter_info(comic: &Comic, chapter_id: i64) -> eyre::Result<ChapterInfo> {
    comic
        .chapter_infos
        .iter()
        .find(|chapter| chapter.chapter_id == chapter_id)
        .cloned()
        .ok_or_eyre(format!("未找到章节ID为`{chapter_id}`的章节信息"))
}

fn enumerate_local_images(chapter_download_dir: &Path) -> eyre::Result<Vec<ChapterPreviewImage>> {
    Ok(enumerate_local_image_paths(chapter_download_dir)?
        .into_iter()
        .enumerate()
        .map(|(index, path)| ChapterPreviewImage {
            index,
            name: path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default(),
        })
        .collect())
}

fn enumerate_local_image_paths(chapter_download_dir: &Path) -> eyre::Result<Vec<PathBuf>> {
    let entries = std::fs::read_dir(chapter_download_dir).wrap_err(format!(
        "读取章节目录`{}`失败",
        chapter_download_dir.display()
    ))?;
    let mut image_paths = Vec::new();
    for entry in entries {
        let entry = entry.wrap_err(format!(
            "读取章节目录`{}`中的条目失败",
            chapter_download_dir.display()
        ))?;
        let path = entry.path();
        if entry
            .file_type()
            .wrap_err(format!("获取`{}`的文件类型失败", path.display()))?
            .is_file()
            && mime_from_path(&path).is_some()
        {
            image_paths.push(path);
        }
    }
    image_paths.sort_by(|a, b| natural_path_compare(a, b));
    Ok(image_paths)
}

fn mime_from_path(path: &Path) -> Option<&'static str> {
    match path
        .extension()
        .and_then(|extension| extension.to_str())?
        .to_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

fn natural_path_compare(a: &Path, b: &Path) -> Ordering {
    let a_name = a.file_name().unwrap_or_default().to_string_lossy();
    let b_name = b.file_name().unwrap_or_default().to_string_lossy();
    natural_compare(&a_name, &b_name).then_with(|| a_name.cmp(&b_name))
}

fn natural_compare(a: &str, b: &str) -> Ordering {
    let a_bytes = a.as_bytes();
    let b_bytes = b.as_bytes();
    let mut a_index = 0;
    let mut b_index = 0;

    while a_index < a_bytes.len() && b_index < b_bytes.len() {
        if a_bytes[a_index].is_ascii_digit() && b_bytes[b_index].is_ascii_digit() {
            let a_start = a_index;
            let b_start = b_index;
            while a_index < a_bytes.len() && a_bytes[a_index].is_ascii_digit() {
                a_index += 1;
            }
            while b_index < b_bytes.len() && b_bytes[b_index].is_ascii_digit() {
                b_index += 1;
            }

            let a_digits = &a_bytes[a_start..a_index];
            let b_digits = &b_bytes[b_start..b_index];
            let a_significant = trim_leading_zeroes(a_digits);
            let b_significant = trim_leading_zeroes(b_digits);
            let ordering = a_significant
                .len()
                .cmp(&b_significant.len())
                .then_with(|| a_significant.cmp(b_significant))
                .then_with(|| a_digits.len().cmp(&b_digits.len()));
            if ordering != Ordering::Equal {
                return ordering;
            }
        } else {
            let ordering = a_bytes[a_index]
                .to_ascii_lowercase()
                .cmp(&b_bytes[b_index].to_ascii_lowercase());
            if ordering != Ordering::Equal {
                return ordering;
            }
            a_index += 1;
            b_index += 1;
        }
    }

    (a_bytes.len() - a_index).cmp(&(b_bytes.len() - b_index))
}

fn trim_leading_zeroes(digits: &[u8]) -> &[u8] {
    let first_significant = digits
        .iter()
        .position(|digit| *digit != b'0')
        .unwrap_or(digits.len().saturating_sub(1));
    &digits[first_significant..]
}

#[cfg(test)]
mod tests {
    use super::natural_compare;
    use std::cmp::Ordering;

    #[test]
    fn natural_compare_orders_numeric_runs_by_value() {
        let mut names = vec![
            "10.jpg".to_owned(),
            "page10.png".to_owned(),
            "2.jpg".to_owned(),
            "page2.png".to_owned(),
            "1.jpg".to_owned(),
        ];
        names.sort_by(|a, b| natural_compare(a, b));
        assert_eq!(
            names,
            ["1.jpg", "2.jpg", "10.jpg", "page2.png", "page10.png"]
        );
    }

    #[test]
    fn natural_compare_handles_large_numbers_and_leading_zeroes() {
        assert_eq!(
            natural_compare("99999999999999999999.jpg", "100000000000000000000.jpg"),
            Ordering::Less
        );
        assert_eq!(natural_compare("1.jpg", "01.jpg"), Ordering::Less);
        assert_eq!(natural_compare("0.jpg", "00.jpg"), Ordering::Less);
    }
}
