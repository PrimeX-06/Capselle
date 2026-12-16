use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureMode {
    #[default]
    Key,
    WindowPrefix,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Status,
    #[cfg(debug_assertions)]
    CapsTrace {
        enabled: Option<bool>,
    },
    Pause,
    Resume,
    TogglePause,
    Reload,
    RestartHook,
    BeginCapture {
        binding: String,
        #[serde(default)]
        mode: CaptureMode,
    },
    EndCapture,
    SubmitCapture,
    ShowSettings,
    ShowCheatsheet,
    Shutdown,
    SetTray {
        visible: bool,
    },
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CapturedKey {
    pub scan_code: u16,
    pub modifier_mask: u16,
    #[serde(default)]
    pub mode: CaptureMode,
    #[serde(default)]
    pub caps: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Status {
    pub running: bool,
    pub paused: bool,
    pub elevated: bool,
    pub profile: String,
    pub last_error: Option<String>,
    pub callbacks: u64,
    pub p99_us: f64,
    pub queue_dropped: u64,
    pub hook_installs: u32,
    pub private_bytes: u64,
    pub working_set: u64,
    pub captured: Option<CapturedKey>,
    pub capture_cancelled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Response {
    pub ok: bool,
    pub message: String,
    pub status: Option<Status>,
}
