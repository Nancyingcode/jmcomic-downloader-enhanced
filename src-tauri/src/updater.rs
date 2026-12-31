use std::{
    cmp::Ordering as CmpOrdering,
    collections::HashMap,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering as AtomicOrdering},
        Arc,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use base64::Engine as _;
use eyre::{eyre, WrapErr};
use minisign_verify::{PublicKey, Signature};
use parking_lot::RwLock;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;
use tauri_specta::Event;
use tokio::io::AsyncWriteExt;

use crate::{
    downloader::{download_manager::DownloadManager, download_task_state::DownloadTaskState},
    errors::{CommandError, CommandResult},
    events::UpdateEvent,
    extensions::AppHandleExt,
    types::{
        Comic, ProxyMode, UpdateChannel, UpdatePhase, UpdateReleaseInfo, UpdateState,
    },
};

const REPO_OWNER: &str = "Nancyingcode";
const REPO_NAME: &str = "jmcomic-downloader-enhanced";
const WINDOWS_X64_TARGET: &str = "windows-x86_64";
const RESUME_TASKS_FILE: &str = "update-resume-tasks.json";
const CHECK_TIMEOUT: Duration = Duration::from_secs(20);

// 更新签名公钥（minisign.pub 文件内容的 Base64）。私钥只保存在 GitHub Secrets，不随应用分发。
const UPDATE_PUBLIC_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDI2MjAwQjkwMEFGNDk3OUEKUldTYWwvUUtrQXNnSnNEaUg4d3ozcTV1SEk2Y1RZNGsvWjZiMGFiVGhrcjAyL0M3U0xmQ3k0OXQK";

pub struct UpdateManager {
    inner: RwLock<UpdateInner>,
    cancel: Arc<AtomicBool>,
}

struct UpdateInner {
    state: UpdateState,
    manifest: Option<RemoteManifest>,
}

impl UpdateManager {
    pub fn new(app: &AppHandle) -> Self {
        let state = UpdateState {
            phase: UpdatePhase::Idle,
            current_version: app.package_info().version.to_string(),
            release: None,
            downloaded: 0,
            total: None,
            error: None,
            last_checked_at: None,
            ready_path: None,
            install_supported: is_install_supported(),
        };
        Self {
            inner: RwLock::new(UpdateInner {
                state,
                manifest: None,
            }),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[derive(Debug, Clone)]
struct RemoteManifest {
    version: String,
    notes: Option<String>,
    pub_date: Option<String>,
    base: Option<String>,
    revision: Option<u32>,
    channel: Option<String>,
    notes_url: Option<String>,
    checksums_url: Option<String>,
    platforms: HashMap<String, RemotePlatform>,
    assets: RemoteAssets,
}

impl<'de> Deserialize<'de> for RemoteManifest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct RawManifest {
            version: String,
            #[serde(default)]
            notes: Option<String>,
            #[serde(default)]
            pub_date: Option<String>,
            #[serde(default)]
            base: Option<String>,
            #[serde(default)]
            revision: Option<u32>,
            #[serde(default)]
            channel: Option<String>,
            #[serde(default)]
            notes_url: Option<String>,
            #[serde(default)]
            checksums_url: Option<String>,
            #[serde(default)]
            platforms: HashMap<String, RemotePlatform>,
            #[serde(default)]
            assets: RemoteAssets,
        }
        let raw = RawManifest::deserialize(deserializer)?;
        Ok(Self {
            version: raw.version,
            notes: raw.notes,
            pub_date: raw.pub_date,
            base: raw.base,
            revision: raw.revision,
            channel: raw.channel,
            notes_url: raw.notes_url,
            checksums_url: raw.checksums_url,
            platforms: raw.platforms,
            assets: raw.assets,
        })
    }
}

#[derive(Debug, Clone, Deserialize)]
struct RemotePlatform {
    #[serde(default)]
    signature: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    size: Option<u64>,
    #[serde(default)]
    sha256: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct RemoteAssets {
    #[serde(default)]
    installer: Option<RemoteAsset>,
    #[serde(default)]
    portable: Option<RemoteAsset>,
}

#[derive(Debug, Clone, Deserialize)]
struct RemoteAsset {
    #[serde(default)]
    url: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    size: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EnhancedVersion {
    base: (u64, u64, u64),
    revision: u64,
    prerelease: Option<String>,
}

fn parse_enhanced_version(value: &str) -> Option<EnhancedVersion> {
    let value = value.trim().trim_start_matches('v');
    let idx = value.find("-enhanced.")?;
    let base_part = &value[..idx];
    let rest = &value[idx + "-enhanced.".len()..];
    let mut base_iter = base_part.split('.');
    let major = base_iter.next()?.parse::<u64>().ok()?;
    let minor = base_iter.next()?.parse::<u64>().ok()?
;
    let patch = base_iter.next()?.parse::<u64>().ok()?;
    if base_iter.next().is_some() {
        return None;
    }
    let (revision_part, prerelease) = match rest.split_once('-') {
        Some((revision, pre)) => (revision, Some(pre.to_string())),
        None => (rest, None),
    };
    let revision = revision_part.parse::<u64>().ok()?;
    if let Some(pre) = &prerelease {
        if pre.is_empty()
            || !pre
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '-')
        {
            return None;
        }
    }
    Some(EnhancedVersion {
        base: (major, minor, patch),
        revision,
        prerelease,
    })
}

fn compare_enhanced(left: &EnhancedVersion, right: &EnhancedVersion) -> CmpOrdering {
    left.base
        .cmp(&right.base)
        .then_with(|| left.revision.cmp(&right.revision))
        .then_with(|| match (&left.prerelease, &right.prerelease) {
            (None, None) => CmpOrdering::Equal,
            (None, Some(_)) => CmpOrdering::Greater,
            (Some(_), None) => CmpOrdering::Less,
            (Some(left_pre), Some(right_pre)) => left_pre.cmp(right_pre),
        })
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis() as u64)
}

fn emit_state(app: &AppHandle, state: &UpdateState) {
    let _ = UpdateEvent::State {
        state: state.clone(),
    }
    .emit(app);
}

fn set_state(
    app: &AppHandle,
    manager: &UpdateManager,
    mutate: impl FnOnce(&mut UpdateState),
) -> UpdateState {
    let state = {
        let mut inner = manager.inner.write();
        mutate(&mut inner.state);
        inner.state.clone()
    };
    emit_state(app, &state);
    state
}

fn build_http_client(app: &AppHandle, timeout: Option<Duration>) -> eyre::Result<Client> {
    let (proxy_mode, proxy_host, proxy_port) = {
        let config = app.get_config();
        let config = config.read();
        (
            config.proxy_mode.clone(),
            config.proxy_host.clone(),
            config.proxy_port,
        )
    };
    let mut builder = Client::builder()
        .user_agent(format!(
            "jmcomic-downloader-enhanced/{}",
            app.package_info().version
        ))
        .connect_timeout(Duration::from_secs(15));
    if let Some(timeout) = timeout {
        builder = builder.timeout(timeout);
    }
    builder = match proxy_mode {
        ProxyMode::System => builder,
        ProxyMode::NoProxy => builder.no_proxy(),
        ProxyMode::Custom => {
            let proxy_url = format!("http://{proxy_host}:{proxy_port}");
            builder.proxy(
                reqwest::Proxy::all(&proxy_url)
                    .wrap_err_with(|| format!("设置更新代理 `{proxy_url}` 失败"))?,
            )
        }
    };
    builder.build().wrap_err("创建更新网络客户端失败")
}

fn pick_manifest_asset(
    release: &GitHubRelease,
    channel: UpdateChannel,
    version: &EnhancedVersion,
) -> Option<String> {
    let has_asset = |name: &str| release.assets.iter().any(|asset| asset.name == name);
    match channel {
        UpdateChannel::Stable => {
            if version.prerelease.is_none() && has_asset("latest.json") {
                Some("latest.json".to_string())
            } else {
                None
            }
        }
        UpdateChannel::Beta => {
            if version.prerelease.is_some() && has_asset("latest-beta.json") {
                return Some("latest-beta.json".to_string());
            }
            if has_asset("latest.json") {
                return Some("latest.json".to_string());
            }
            if has_asset("latest-beta.json") {
                return Some("latest-beta.json".to_string());
            }
            None
        }
    }
}

async fn fetch_manifest(app: &AppHandle, channel: UpdateChannel) -> eyre::Result<Option<RemoteManifest>> {
    let client = build_http_client(app, Some(CHECK_TIMEOUT))?;
    let api_url = format!(
        "https://api.github.com/repos/{REPO_OWNER}/{REPO_NAME}/releases?per_page=30"
    );
    let api_result = async {
        let response = client
            .get(&api_url)
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .send()
            .await
            .wrap_err("请求 GitHub Releases 失败")?;
        if !response.status().is_success() {
            return Err(eyre!(
                "GitHub Releases 接口返回状态码 {}",
                response.status().as_u16()
            ));
        }
        let releases: Vec<GitHubRelease> = response
            .json()
            .await
            .wrap_err("解析 GitHub Releases 响应失败")?;
        let mut best: Option<(EnhancedVersion, String)> = None;
        for release in releases {
            if release.draft {
                continue;
            }
            let Some(version) = parse_enhanced_version(&release.tag_name) else {
                continue;
            };
            if channel == UpdateChannel::Stable
                && (release.prerelease || version.prerelease.is_some())
            {
                continue;
            }
            let Some(asset_name) = pick_manifest_asset(&release, channel, &version) else {
                continue;
            };
            let Some(asset) = release.assets.iter().find(|item| item.name == asset_name) else {
                continue;
            };
            let is_better = match &best {
                None => true,
                Some((best_version, _)) => {
                    compare_enhanced(&version, best_version) == CmpOrdering::Greater
                }
            };
            if is_better {
                best = Some((version, asset.browser_download_url.clone()));
            }
        }
        let Some((_, manifest_url)) = best else {
            return Ok(None);
        };
        let response = client
            .get(&manifest_url)
            .send()
            .await
            .wrap_err("下载更新清单失败")?;
        if !response.status().is_success() {
            return Err(eyre!(
                "更新清单请求失败（状态码 {}）",
                response.status().as_u16()
            ));
        }
        let manifest: RemoteManifest = response.json().await.wrap_err("解析更新清单失败")?;
        Ok(Some(manifest))
    }
    .await;

    match api_result {
        Ok(result) => Ok(result),
        Err(api_err) if channel == UpdateChannel::Stable => {
            // GitHub API 被限流或不可用时，稳定通道回落到 latest 直链
            let direct = format!(
                "https://github.com/{REPO_OWNER}/{REPO_NAME}/releases/latest/download/latest.json"
            );
            let response = client
                .get(&direct)
                .send()
                .await
                .wrap_err("请求更新清单失败")?;
            if response.status() == reqwest::StatusCode::NOT_FOUND {
                return Ok(None);
            }
            if !response.status().is_success() {
                return Err(eyre!(
                    "更新清单请求失败（状态码 {}）：{api_err:#}",
                    response.status().as_u16()
                ));
            }
            let manifest: RemoteManifest = response
                .json()
                .await
                .wrap_err("解析更新清单失败")?;
            Ok(Some(manifest))
        }
        Err(err) => Err(err),
    }
}

fn url_file_name(url: &str) -> Option<String> {
    let name = url.rsplit('/').next()?.split('?').next()?.trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

fn sanitize_file_name(input: &str) -> Option<String> {
    let base = input
        .rsplit(['/', '\\'])
        .next()?
        .split('?')
        .next()?
        .trim();
    if base.is_empty()
        || base == "."
        || base == ".."
        || !base
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'))
    {
        return None;
    }
    Some(base.to_string())
}

fn sanitize_version(version: &str) -> String {
    let cleaned: String = version
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'))
        .collect();
    if cleaned.is_empty() {
        "unknown".to_string()
    } else {
        cleaned
    }
}

fn resolve_release(
    app: &AppHandle,
    channel: UpdateChannel,
    manifest: RemoteManifest,
) -> eyre::Result<Option<(UpdateReleaseInfo, RemoteManifest)>> {
    let Some(remote_version) = parse_enhanced_version(&manifest.version) else {
        return Err(eyre!("更新清单版本号无效：{}", manifest.version));
    };
    if channel == UpdateChannel::Stable
        && (manifest.channel.as_deref() == Some("beta") || remote_version.prerelease.is_some())
    {
        return Ok(None);
    }
    let current_version_text = app.package_info().version.to_string();
    let Some(current_version) = parse_enhanced_version(&current_version_text) else {
        return Err(eyre!("当前安装版本格式不是 enhanced 版本：{current_version_text}"));
    };
    if compare_enhanced(&remote_version, &current_version) != CmpOrdering::Greater {
        return Ok(None);
    }
    let Some(platform) = manifest.platforms.get(WINDOWS_X64_TARGET) else {
        return Err(eyre!("更新清单缺少 Windows x64 安装包信息"));
    };
    if platform.url.trim().is_empty() || platform.signature.trim().is_empty() {
        return Err(eyre!("更新清单中的安装包地址或签名缺失"));
    }
    let base = manifest.base.clone().unwrap_or_else(|| {
        format!(
            "{}.{}.{}",
            remote_version.base.0, remote_version.base.1, remote_version.base.2
        )
    });
    let revision = manifest
        .revision
        .unwrap_or_else(|| u32::try_from(remote_version.revision).unwrap_or(u32::MAX));
    let install_asset = manifest
        .assets
        .installer
        .as_ref()
        .filter(|asset| !asset.url.trim().is_empty());
    let install_url = install_asset
        .map(|asset| asset.url.clone())
        .unwrap_or_else(|| platform.url.clone());
    let install_name = install_asset
        .and_then(|asset| asset.name.clone())
        .filter(|name| !name.trim().is_empty())
        .or_else(|| url_file_name(&install_url))
        .unwrap_or_else(|| format!("jmcomic-downloader_{}_windows_x64.exe", manifest.version));
    let install_size = install_asset
        .and_then(|asset| asset.size)
        .or(platform.size);
    let portable = manifest
        .assets
        .portable
        .as_ref()
        .filter(|asset| !asset.url.trim().is_empty());
    let (portable_url, portable_name, portable_size) = if let Some(asset) = portable {
        let name = asset
            .name
            .clone()
            .filter(|name| !name.trim().is_empty())
            .or_else(|| url_file_name(&asset.url))
            .unwrap_or_else(|| "portable.zip".to_string());
        (
            Some(asset.url.clone()),
            Some(name),
            asset.size,
        )
    } else {
        (None, None, None)
    };
    let notes_url = manifest.notes_url.clone().or_else(|| {
        Some(format!(
            "https://github.com/{REPO_OWNER}/{REPO_NAME}/releases/tag/v{}",
            manifest.version
        ))
    });
    let info = UpdateReleaseInfo {
        version: manifest.version.clone(),
        base,
        revision,
        prerelease: remote_version.prerelease.clone(),
        channel: manifest.channel.clone().unwrap_or_else(|| match channel {
            UpdateChannel::Stable => "stable".to_string(),
            UpdateChannel::Beta => "beta".to_string(),
        }),
        notes: manifest.notes.clone().unwrap_or_default(),
        pub_date: manifest.pub_date.clone().unwrap_or_default(),
        install_url,
        install_name,
        install_size,
        portable_url,
        portable_name,
        portable_size,
        notes_url,
    };
    Ok(Some((info, manifest)))
}

fn parse_checksum_line(text: &str, file_name: &str) -> Option<String> {
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(name) = parts.next() else {
            continue;
        };
        let name = name.trim_start_matches('*');
        let matched = name == file_name
            || name.ends_with(&format!("/{file_name}"))
            || name.ends_with(&format!("\\{file_name}"));
        if matched
            && hash.len() == 64
            && hash.chars().all(|ch| ch.is_ascii_hexdigit())
        {
            return Some(hash.to_string());
        }
    }
    None
}

fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

fn verify_minisign_signature(bytes: &[u8], signature_base64: &str) -> eyre::Result<()> {
    use base64::engine::general_purpose::STANDARD;
    let public_key_text = STANDARD
        .decode(UPDATE_PUBLIC_KEY)
        .wrap_err("内置更新公钥 Base64 解码失败")?;
    let public_key_text = String::from_utf8(public_key_text).wrap_err("内置更新公钥不是 UTF-8")?;
    let public_key = PublicKey::decode(&public_key_text)
        .map_err(|err| eyre!("解析内置更新公钥失败：{err}"))?;
    let signature_text = STANDARD
        .decode(signature_base64.trim())
        .wrap_err("更新签名 Base64 解码失败")?;
    let signature_text = String::from_utf8(signature_text).wrap_err("更新签名不是 UTF-8")?;
    let signature = Signature::decode(&signature_text)
        .map_err(|err| eyre!("解析更新签名失败：{err}"))?;
    public_key
        .verify(bytes, &signature, true)
        .map_err(|err| eyre!("更新签名验证失败：{err}"))?;
    Ok(())
}

async fn verify_downloaded_package(
    client: &Client,
    manifest: &RemoteManifest,
    release: &UpdateReleaseInfo,
    file_name: &str,
    bytes: &[u8],
) -> eyre::Result<()> {
    let Some(platform) = manifest.platforms.get(WINDOWS_X64_TARGET) else {
        return Err(eyre!("更新清单缺少 Windows x64 安装包信息"));
    };
    let computed = sha256_hex(bytes);
    let mut expected_hashes: Vec<String> = Vec::new();
    if let Some(expected) = platform
        .sha256
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        expected_hashes.push(expected.to_ascii_lowercase());
    }
    if let Some(checksums_url) = manifest
        .checksums_url
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let response = client
            .get(checksums_url)
            .timeout(Duration::from_secs(15))
            .send()
            .await
            .wrap_err("下载 SHA256SUMS.txt 失败")?;
        if !response.status().is_success() {
            return Err(eyre!(
                "下载 SHA256SUMS.txt 失败（HTTP {}）",
                response.status().as_u16()
            ));
        }
        let text = response.text().await.wrap_err("读取 SHA256SUMS.txt 失败")?;
        let expected = parse_checksum_line(&text, file_name)
            .ok_or_else(|| eyre!("SHA256SUMS.txt 中未找到 {file_name} 的校验和"))?;
        expected_hashes.push(expected.to_ascii_lowercase());
    }
    if expected_hashes.is_empty() {
        return Err(eyre!("更新清单缺少 SHA256 校验信息"));
    }
    for expected in &expected_hashes {
        if expected != &computed {
            return Err(eyre!(
                "安装包 SHA256 校验不一致（期望 {expected}，实际 {computed}）"
            ));
        }
    }
    verify_minisign_signature(bytes, &platform.signature).wrap_err("更新签名校验失败")?;
    if release.version != manifest.version {
        return Err(eyre!("更新清单版本与发布信息不一致"));
    }
    Ok(())
}

fn handle_download_failure(app: &AppHandle, err: &eyre::Report) {
    let manager = app.state::<UpdateManager>();
    if manager.cancel.load(AtomicOrdering::SeqCst) {
        manager.cancel.store(false, AtomicOrdering::SeqCst);
        set_state(app, &manager, |state| {
            state.phase = UpdatePhase::Available;
            state.downloaded = 0;
            state.error = None;
            state.ready_path = None;
        });
        return;
    }
    let message = format!("{err:#}");
    set_state(app, &manager, |state| {
        state.phase = UpdatePhase::Error;
        state.error = Some(message);
        state.downloaded = 0;
        state.ready_path = None;
    });
}

async fn run_download_task(
    app: AppHandle,
    release: UpdateReleaseInfo,
    manifest: RemoteManifest,
) -> eyre::Result<()> {
    let manager = app.state::<UpdateManager>();
    let client = build_http_client(&app, None)?;
    let mut response = client
        .get(&release.install_url)
        .header(reqwest::header::ACCEPT, "application/octet-stream")
        .send()
        .await
        .wrap_err("请求安装包失败")?;
    if !response.status().is_success() {
        return Err(eyre!(
            "安装包下载失败（HTTP {}）",
            response.status().as_u16()
        ));
    }
    let total = response.content_length().or(release.install_size);
    if total.is_some() {
        set_state(&app, &manager, |state| {
            state.total = total;
        });
    }
    let app_data_dir = app.path().app_data_dir().wrap_err("获取应用数据目录失败")?;
    let updates_dir = app_data_dir.join("updates");
    let dir = updates_dir.join(sanitize_version(&release.version));
    tokio::fs::create_dir_all(&dir)
        .await
        .wrap_err("创建更新缓存目录失败")?;
    let file_name = sanitize_file_name(&release.install_name).unwrap_or_else(|| {
        format!("jmcomic-downloader_{}_windows_x64.exe", release.version)
    });
    let final_path = dir.join(&file_name);
    let part_path = dir.join(format!("{file_name}.part"));
    let mut file = tokio::fs::File::create(&part_path)
        .await
        .wrap_err("创建更新临时文件失败")?;
    let mut downloaded: u64 = 0;
    let mut last_emit = Instant::now();
    while let Some(chunk) = response.chunk().await.wrap_err("读取安装包数据失败")? {
        if manager.cancel.load(AtomicOrdering::SeqCst) {
            drop(file);
            let _ = tokio::fs::remove_file(&part_path).await;
            manager.cancel.store(false, AtomicOrdering::SeqCst);
            set_state(&app, &manager, |state| {
                state.phase = UpdatePhase::Available;
                state.downloaded = 0;
                state.error = None;
            });
            return Ok(());
        }
        file.write_all(&chunk)
            .await
            .wrap_err("写入更新安装包失败")?;
        downloaded += chunk.len() as u64;
        if last_emit.elapsed() >= Duration::from_millis(120) {
            set_state(&app, &manager, |state| {
                state.downloaded = downloaded;
                state.total = total;
            });
            last_emit = Instant::now();
        }
    }
    file.flush().await.wrap_err("刷新更新安装包失败")?;
    drop(file);
    if manager.cancel.load(AtomicOrdering::SeqCst) {
        let _ = tokio::fs::remove_file(&part_path).await;
        manager.cancel.store(false, AtomicOrdering::SeqCst);
        set_state(&app, &manager, |state| {
            state.phase = UpdatePhase::Available;
            state.downloaded = 0;
            state.error = None;
        });
        return Ok(());
    }
    tokio::fs::rename(&part_path, &final_path)
        .await
        .wrap_err("保存更新安装包失败")?;
    set_state(&app, &manager, |state| {
        state.phase = UpdatePhase::Verifying;
        state.downloaded = downloaded;
        state.total = Some(downloaded);
        state.error = None;
    });
    let bytes = tokio::fs::read(&final_path)
        .await
        .wrap_err("读取更新安装包失败")?;
    verify_downloaded_package(&client, &manifest, &release, &file_name, &bytes).await?;
    if manager.cancel.load(AtomicOrdering::SeqCst) {
        let _ = tokio::fs::remove_file(&final_path).await;
        manager.cancel.store(false, AtomicOrdering::SeqCst);
        set_state(&app, &manager, |state| {
            state.phase = UpdatePhase::Available;
            state.downloaded = 0;
            state.error = None;
        });
        return Ok(());
    }
    let size = bytes.len() as u64;
    set_state(&app, &manager, |state| {
        state.phase = UpdatePhase::Ready;
        state.ready_path = Some(final_path.to_string_lossy().to_string());
        state.downloaded = size;
        state.total = Some(size);
        state.error = None;
    });
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn get_update_state(app: AppHandle) -> UpdateState {
    app.state::<UpdateManager>().inner.read().state.clone()
}

#[tauri::command]
#[specta::specta]
pub async fn check_for_update(app: AppHandle) -> UpdateState {
    let manager = app.state::<UpdateManager>();
    let phase = manager.inner.read().state.phase;
    if matches!(
        phase,
        UpdatePhase::Checking
            | UpdatePhase::Downloading
            | UpdatePhase::Verifying
            | UpdatePhase::Ready
            | UpdatePhase::Installing
    ) {
        return manager.inner.read().state.clone();
    }
    set_state(&app, &manager, |state| {
        state.phase = UpdatePhase::Checking;
        state.error = None;
    });
    let channel = app.get_config().read().update_channel;
    match fetch_manifest(&app, channel).await {
        Ok(manifest_option) => {
            let resolved = manifest_option
                .map(|manifest| resolve_release(&app, channel, manifest))
                .transpose()
                .map(Option::flatten);
            match resolved {
                Ok(Some((info, manifest))) => {
                    let total = info.install_size;
                    manager.inner.write().manifest = Some(manifest);
                    let checked_at = now_millis();
                    set_state(&app, &manager, |state| {
                        state.phase = UpdatePhase::Available;
                        state.release = Some(info);
                        state.downloaded = 0;
                        state.total = total;
                        state.error = None;
                        state.last_checked_at = Some(checked_at);
                        state.ready_path = None;
                    })
                }
                Ok(None) => {
                    manager.inner.write().manifest = None;
                    let checked_at = now_millis();
                    set_state(&app, &manager, |state| {
                        state.phase = UpdatePhase::UpToDate;
                        state.release = None;
                        state.downloaded = 0;
                        state.total = None;
                        state.error = None;
                        state.last_checked_at = Some(checked_at);
                        state.ready_path = None;
                    })
                }
                Err(err) => {
                    manager.inner.write().manifest = None;
                    let checked_at = now_millis();
                    let message = format!("{err:#}");
                    set_state(&app, &manager, |state| {
                        state.phase = UpdatePhase::Error;
                        state.release = None;
                        state.downloaded = 0;
                        state.total = None;
                        state.error = Some(message);
                        state.last_checked_at = Some(checked_at);
                        state.ready_path = None;
                    })
                }
            }
        }
        Err(err) => {
            manager.inner.write().manifest = None;
            let checked_at = now_millis();
            let message = format!("{err:#}");
            set_state(&app, &manager, |state| {
                state.phase = UpdatePhase::Error;
                state.release = None;
                state.downloaded = 0;
                state.total = None;
                state.error = Some(message);
                state.last_checked_at = Some(checked_at);
                state.ready_path = None;
            })
        }
    }
}

#[tauri::command]
#[specta::specta]
pub fn download_update(app: AppHandle) -> CommandResult<UpdateState> {
    let manager = app.state::<UpdateManager>();
    let (phase, release, manifest) = {
        let inner = manager.inner.read();
        (
            inner.state.phase,
            inner.state.release.clone(),
            inner.manifest.clone(),
        )
    };
    if matches!(
        phase,
        UpdatePhase::Downloading | UpdatePhase::Verifying | UpdatePhase::Ready | UpdatePhase::Installing
    ) {
        return Ok(manager.inner.read().state.clone());
    }
    let Some(release) = release else {
        return Err(CommandError::from(
            "下载更新失败",
            eyre!("当前没有可下载的更新，请先检查更新"),
        ));
    };
    let Some(manifest) = manifest else {
        return Err(CommandError::from(
            "下载更新失败",
            eyre!("缺少更新清单信息，请重新检查更新"),
        ));
    };
    manager.cancel.store(false, AtomicOrdering::SeqCst);
    let total = release.install_size;
    let state = set_state(&app, &manager, |state| {
        state.phase = UpdatePhase::Downloading;
        state.downloaded = 0;
        state.total = total;
        state.error = None;
        state.ready_path = None;
    });
    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(err) = run_download_task(app_handle.clone(), release, manifest).await {
            handle_download_failure(&app_handle, &err);
        }
    });
    Ok(state)
}

#[tauri::command]
#[specta::specta]
pub fn cancel_update_download(app: AppHandle) -> UpdateState {
    let manager = app.state::<UpdateManager>();
    let phase = manager.inner.read().state.phase;
    if matches!(phase, UpdatePhase::Downloading | UpdatePhase::Verifying) {
        manager.cancel.store(true, AtomicOrdering::SeqCst);
    }
    let state = manager.inner.read().state.clone();
    state
}

#[derive(Debug, Serialize, Deserialize)]
struct PendingResumeTask {
    comic: Comic,
    chapter_id: i64,
}

fn pause_downloads_for_install(app: &AppHandle) -> eyre::Result<usize> {
    let should_pause = app.get_config().read().pause_downloads_before_install;
    if !should_pause {
        return Ok(0);
    }
    let manager = app.state::<DownloadManager>();
    let mut pending: Vec<PendingResumeTask> = Vec::new();
    {
        let tasks = manager.download_tasks.read();
        for task in tasks.values() {
            let state = *task.state_sender.borrow();
            if matches!(
                state,
                DownloadTaskState::Pending | DownloadTaskState::Downloading
            ) {
                task.set_state(DownloadTaskState::Paused);
                pending.push(PendingResumeTask {
                    comic: (*task.comic).clone(),
                    chapter_id: task.chapter_info.chapter_id,
                });
            }
        }
    }
    if !pending.is_empty() {
        let app_data_dir = app.path().app_data_dir()?;
        let resume_path = app_data_dir.join(RESUME_TASKS_FILE);
        let json = serde_json::to_string_pretty(&pending)?;
        std::fs::write(&resume_path, json)
            .wrap_err("保存待恢复下载任务失败")?;
    }
    Ok(pending.len())
}

pub fn restore_pending_download_tasks(app: &AppHandle) {
    let Ok(app_data_dir) = app.path().app_data_dir() else {
        return;
    };
    let resume_path = app_data_dir.join(RESUME_TASKS_FILE);
    if !resume_path.exists() {
        return;
    }
    let tasks: Vec<PendingResumeTask> = match std::fs::read_to_string(&resume_path) {
        Ok(content) => match serde_json::from_str(&content) {
            Ok(tasks) => tasks,
            Err(err) => {
                tracing::warn!(error = %err, "读取待恢复下载任务失败");
                let _ = std::fs::remove_file(&resume_path);
                return;
            }
        },
        Err(err) => {
            tracing::warn!(error = %err, "读取待恢复下载任务文件失败");
            return;
        }
    };
    if tasks.is_empty() {
        let _ = std::fs::remove_file(&resume_path);
        return;
    }
    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        // 等待前端事件监听准备完成后再重建下载任务，避免错过 TaskCreate 事件
        tokio::time::sleep(Duration::from_secs(3)).await;
        let manager = app_handle.state::<DownloadManager>();
        for task in tasks {
            if let Err(err) = manager.create_download_task(task.comic, task.chapter_id) {
                tracing::warn!(chapter_id = task.chapter_id, error = %err, "恢复更新前暂停的下载任务失败");
            }
        }
        let _ = std::fs::remove_file(&resume_path);
    });
}

#[tauri::command(async)]
#[specta::specta]
pub fn install_update(app: AppHandle) -> CommandResult<()> {
    let manager = app.state::<UpdateManager>();
    let state = manager.inner.read().state.clone();
    if state.phase != UpdatePhase::Ready {
        return Err(CommandError::from(
            "安装更新失败",
            eyre!("更新尚未下载并校验完成"),
        ));
    }
    let Some(ready_path) = state.ready_path.clone() else {
        return Err(CommandError::from(
            "安装更新失败",
            eyre!("未找到已下载的更新安装包"),
        ));
    };
    let path = PathBuf::from(&ready_path);
    if !path.exists() {
        return Err(CommandError::from(
            "安装更新失败",
            eyre!("更新安装包已不存在，请重新下载"),
        ));
    }
    if !cfg!(target_os = "windows") {
        return Err(CommandError::from(
            "安装更新失败",
            eyre!("当前平台不支持应用内安装更新，请前往 Release 页面手动下载"),
        ));
    }
    if !state.install_supported {
        return Err(CommandError::from(
            "安装更新失败",
            eyre!("当前运行形态不支持应用内自动安装（便携版请手动运行已下载的安装包）"),
        ));
    }
    let paused = pause_downloads_for_install(&app)
        .map_err(|err| CommandError::from("暂停下载任务失败", err))?;
    tracing::info!(paused, "安装更新前已暂停下载任务");
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        Command::new(&path)
            .args(["/P", "/R", "/UPDATE"])
            .spawn()
            .wrap_err("启动更新安装包失败")
            .map_err(|err| CommandError::from("启动更新安装包失败", err))?;
    }
    set_state(&app, &manager, |state| {
        state.phase = UpdatePhase::Installing;
    });
    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(400)).await;
        app_handle.exit(0);
    });
    Ok(())
}

#[tauri::command(async)]
#[specta::specta]
pub fn open_update_path(app: AppHandle) -> CommandResult<()> {
    let manager = app.state::<UpdateManager>();
    let ready_path = manager.inner.read().state.ready_path.clone();
    if let Some(path) = ready_path {
        if PathBuf::from(&path).exists() {
            app.opener()
                .reveal_item_in_dir(&path)
                .map_err(|err| CommandError::from("打开更新目录失败", err))?;
            return Ok(());
        }
    }
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|err| CommandError::from("获取应用数据目录失败", err))?;
    let updates_dir = app_data_dir.join("updates");
    let _ = std::fs::create_dir_all(&updates_dir);
    app.opener()
        .open_path(updates_dir.to_string_lossy().to_string(), None::<&str>)
        .map_err(|err| CommandError::from("打开更新目录失败", err))?;
    Ok(())
}

#[tauri::command(async)]
#[specta::specta]
pub fn open_update_url(app: AppHandle, url: String) -> CommandResult<()> {
    let prefix = format!("https://github.com/{REPO_OWNER}/{REPO_NAME}/");
    if !url.starts_with(&prefix) {
        return Err(CommandError::from(
            "打开链接失败",
            eyre!("只允许打开本项目的 GitHub Release 地址"),
        ));
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|err| CommandError::from("打开链接失败", err))?;
    Ok(())
}

fn is_install_supported() -> bool {
    #[cfg(target_os = "windows")]
    {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return dir.join("uninstall.exe").exists() || dir.join("unins000.exe").exists();
            }
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::STANDARD;

    #[test]
    fn parses_and_orders_enhanced_versions() {
        let v4 = parse_enhanced_version("0.18.0-enhanced.4").expect("parse v4");
        let v5 = parse_enhanced_version("v0.18.0-enhanced.5").expect("parse v5");
        let v12 = parse_enhanced_version("0.18.0-enhanced.12").expect("parse v12");
        let next_base = parse_enhanced_version("0.19.0-enhanced.1").expect("parse next base");
        assert_eq!(v4.revision, 4);
        assert_eq!(v4.prerelease, None);
        assert_eq!(compare_enhanced(&v5, &v4), CmpOrdering::Greater);
        assert_eq!(compare_enhanced(&v12, &v5), CmpOrdering::Greater);
        assert_eq!(compare_enhanced(&next_base, &v12), CmpOrdering::Greater);
        assert!(parse_enhanced_version("0.18.0").is_none());
        assert!(parse_enhanced_version("0.18-enhanced.4").is_none());
    }

    #[test]
    fn orders_prerelease_before_stable() {
        let beta = parse_enhanced_version("0.18.0-enhanced.5-beta.1").expect("parse beta");
        let stable = parse_enhanced_version("0.18.0-enhanced.5").expect("parse stable");
        assert_eq!(compare_enhanced(&beta, &stable), CmpOrdering::Less);
        assert_eq!(beta.prerelease.as_deref(), Some("beta.1"));
    }

    #[test]
    fn parses_sha256sums_lines() {
        let text = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  jm.exe\nbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb *portable.zip\n";
        assert_eq!(
            parse_checksum_line(text, "jm.exe").as_deref(),
            Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        );
        assert_eq!(
            parse_checksum_line(text, "portable.zip").as_deref(),
            Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")
        );
        assert!(parse_checksum_line(text, "missing.exe").is_none());
    }

    #[test]
    fn decodes_embedded_update_public_key() {
        let decoded = STANDARD
            .decode(UPDATE_PUBLIC_KEY)
            .expect("base64 decode public key");
        let text = String::from_utf8(decoded).expect("utf8 public key");
        PublicKey::decode(&text).expect("minisign public key decode");
    }
}
