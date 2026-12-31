use std::path::{Path, PathBuf};

use crate::types::{DownloadFormat, ProxyMode, UpdateChannel};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager};

pub const API_DOMAIN_3: &str = "www.cdnhth.net";
pub const API_DOMAIN_4: &str = "www.cdnbea.net";
pub const MAX_API_DOMAIN_COUNT: usize = 5;
/// 固定线路为 3、4，一键拉取线路与固定线路合计不超过 5 条
pub const MAX_FETCHED_API_DOMAIN_COUNT: usize = MAX_API_DOMAIN_COUNT - 2;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub username: String,
    pub password: String,
    pub download_dir: PathBuf,
    pub export_dir: PathBuf,
    pub download_format: DownloadFormat,
    pub dir_fmt: String,
    pub proxy_mode: ProxyMode,
    pub proxy_host: String,
    pub proxy_port: u16,
    pub enable_file_logger: bool,
    pub chapter_concurrency: usize,
    pub chapter_download_interval_sec: u64,
    pub img_concurrency: usize,
    pub img_download_interval_sec: u64,
    pub download_all_favorites_interval_sec: u64,
    pub update_downloaded_comics_interval_sec: u64,
    pub api_domain_mode: ApiDomainMode,
    pub custom_api_domain: String,
    pub fetched_api_domains: Vec<String>,
    pub should_download_cover: bool,
    pub create_pdf_concurrency: usize,
    pub enable_merge_pdf: bool,
    /// 导出跳过模式
    pub export_skip_mode: ExportSkipMode,
    /// 更新与推送设置
    pub update_channel: UpdateChannel,
    pub auto_check_updates: bool,
    pub auto_download_updates: bool,
    pub pause_downloads_before_install: bool,
    pub remind_later_hours: u64,
}

impl Config {
    pub fn new(app: &AppHandle) -> eyre::Result<Self> {
        let app_data_dir = app.path().app_data_dir()?;
        let config_path = app_data_dir.join("config.json");

        let config = if config_path.exists() {
            let config_string = std::fs::read_to_string(config_path)?;
            match serde_json::from_str::<serde_json::Value>(&config_string) {
                // 解析为 JSON 值后与默认配置合并，兼容旧版本缺少或已下线的配置项
                Ok(config_value) => Config::merge_config_value(config_value, &app_data_dir),
                Err(_) => Config::default(&app_data_dir),
            }
        } else {
            Config::default(&app_data_dir)
        };
        config.save(app)?;
        Ok(config)
    }

    pub fn save(&self, app: &AppHandle) -> eyre::Result<()> {
        let resource_dir = app.path().app_data_dir()?;
        let config_path = resource_dir.join("config.json");
        let config_string = serde_json::to_string_pretty(self)?;
        std::fs::write(config_path, config_string)?;
        Ok(())
    }

    pub fn get_api_domain(&self) -> String {
        match self.api_domain_mode {
            ApiDomainMode::Domain3 => API_DOMAIN_3.to_string(),
            ApiDomainMode::Domain4 => API_DOMAIN_4.to_string(),
            ApiDomainMode::Fetched1 => self.fetched_domain(0),
            ApiDomainMode::Fetched2 => self.fetched_domain(1),
            ApiDomainMode::Fetched3 => self.fetched_domain(2),
            ApiDomainMode::Custom => self.custom_api_domain.clone(),
        }
    }

    /// 当前配置下登录页可探测的线路域名：固定线路在前，已拉取线路在后，必要时包含自定义线路
    pub fn get_configured_api_domains(&self) -> Vec<String> {
        let mut domains = vec![API_DOMAIN_3.to_string(), API_DOMAIN_4.to_string()];
        for domain in self
            .fetched_api_domains
            .iter()
            .take(MAX_FETCHED_API_DOMAIN_COUNT)
        {
            let domain = domain.trim();
            if !domain.is_empty() && !domains.iter().any(|item| item == domain) {
                domains.push(domain.to_string());
            }
        }
        if self.api_domain_mode == ApiDomainMode::Custom {
            let custom_domain = self.custom_api_domain.trim();
            if !custom_domain.is_empty() && !domains.iter().any(|item| item == custom_domain) {
                domains.push(custom_domain.to_string());
            }
        }
        domains
    }

    fn fetched_domain(&self, index: usize) -> String {
        // 拉取列表被下次拉取整体覆盖后可能变短，越界时回落到固定线路3
        self.fetched_api_domains
            .get(index)
            .cloned()
            .unwrap_or_else(|| API_DOMAIN_3.to_string())
    }

    fn merge_config_value(mut json_value: serde_json::Value, app_data_dir: &Path) -> Config {
        let serde_json::Value::Object(ref mut map) = json_value else {
            return Config::default(app_data_dir);
        };
        // 旧版本配置可能仍选择已下线的线路1/2/5，统一回落到固定线路3，避免整份配置被重置
        if let Some(mode) = map.get_mut("apiDomainMode") {
            if let Some(mode_str) = mode.as_str() {
                if matches!(mode_str, "Domain1" | "Domain2" | "Domain5") {
                    *mode = serde_json::Value::String("Domain3".to_string());
                }
            }
        }
        let Ok(default_config_value) = serde_json::to_value(Config::default(app_data_dir)) else {
            return Config::default(app_data_dir);
        };
        let serde_json::Value::Object(default_map) = default_config_value else {
            return Config::default(app_data_dir);
        };
        for (key, value) in default_map {
            map.entry(key).or_insert(value);
        }
        let Ok(config) = serde_json::from_value(json_value) else {
            return Config::default(app_data_dir);
        };
        config
    }

    fn default(app_data_dir: &Path) -> Config {
        let cpu_core_num = std::thread::available_parallelism()
            .map(std::num::NonZero::get)
            .unwrap_or(1);

        Config {
            username: String::new(),
            password: String::new(),
            download_dir: app_data_dir.join("漫画下载"),
            export_dir: app_data_dir.join("漫画导出"),
            download_format: DownloadFormat::default(),
            dir_fmt: "{comic_title}/{chapter_title}".to_string(),
            proxy_mode: ProxyMode::default(),
            proxy_host: "127.0.0.1".to_string(),
            proxy_port: 7890,
            enable_file_logger: true,
            chapter_concurrency: 3,
            chapter_download_interval_sec: 0,
            img_concurrency: 20,
            img_download_interval_sec: 0,
            download_all_favorites_interval_sec: 0,
            update_downloaded_comics_interval_sec: 0,
            api_domain_mode: ApiDomainMode::Domain3,
            custom_api_domain: API_DOMAIN_3.to_string(),
            fetched_api_domains: Vec::new(),
            should_download_cover: true,
            create_pdf_concurrency: cpu_core_num,
            enable_merge_pdf: true,
            export_skip_mode: ExportSkipMode::default(),
            update_channel: UpdateChannel::default(),
            auto_check_updates: true,
            auto_download_updates: true,
            pause_downloads_before_install: true,
            remind_later_hours: 24,
        }
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub enum ApiDomainMode {
    #[default]
    Domain3,
    Domain4,
    Fetched1,
    Fetched2,
    Fetched3,
    Custom,
}

/// 导出跳过模式
#[derive(Default, Debug, Copy, Clone, PartialEq, Serialize, Deserialize, Type)]
pub enum ExportSkipMode {
    /// 每次重新导出所有章节
    #[default]
    None,
    /// 跳过本地已存在的导出文件
    SkipExisting,
    /// 跳过曾导出过的章节（即使本地文件已删除）
    SkipExported,
}
