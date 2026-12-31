use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum UpdateChannel {
    #[default]
    Stable,
    Beta,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum UpdatePhase {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available,
    Downloading,
    Verifying,
    Ready,
    Installing,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateReleaseInfo {
    pub version: String,
    pub base: String,
    pub revision: u32,
    pub prerelease: Option<String>,
    pub channel: String,
    pub notes: String,
    pub pub_date: String,
    pub install_url: String,
    pub install_name: String,
    pub install_size: Option<u64>,
    pub portable_url: Option<String>,
    pub portable_name: Option<String>,
    pub portable_size: Option<u64>,
    pub notes_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateState {
    pub phase: UpdatePhase,
    pub current_version: String,
    pub release: Option<UpdateReleaseInfo>,
    pub downloaded: u64,
    pub total: Option<u64>,
    pub error: Option<String>,
    pub last_checked_at: Option<u64>,
    pub ready_path: Option<String>,
    pub install_supported: bool,
}
