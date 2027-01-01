use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Dashboard,
    History,
    Dictionary,
    Statistics,
    Models,
    Tts,
    Settings,
}

impl Route {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "dashboard" => Some(Self::Dashboard),
            "history" => Some(Self::History),
            "dictionary" => Some(Self::Dictionary),
            "statistics" => Some(Self::Statistics),
            "models" => Some(Self::Models),
            "tts" => Some(Self::Tts),
            "settings" => Some(Self::Settings),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::History => "History",
            Self::Dictionary => "Dictionary",
            Self::Statistics => "Statistics",
            Self::Models => "Speech Models",
            Self::Tts => "Text to Speech",
            Self::Settings => "Settings",
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::Dashboard,
            Self::History,
            Self::Dictionary,
            Self::Statistics,
            Self::Models,
            Self::Tts,
            Self::Settings,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RecordingMode {
    Hold,
    Toggle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PillPosition {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictionaryEntry {
    pub id: String,
    pub trigger: String,
    pub replacement: String,
    pub is_enabled: bool,
    pub match_whole_word: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub theme: Theme,
    pub hotkey: String,
    pub recording_mode: RecordingMode,
    pub selected_model: String,
    #[serde(default)]
    pub selected_tts_model: String,
    pub language: String,
    pub recent_languages: Vec<String>,
    pub input_device: String,
    pub auto_edit: bool,
    pub smart_trailing_punctuation: bool,
    pub restore_clipboard: bool,
    pub always_show_pill: bool,
    pub pill_position: PillPosition,
    pub show_tray_icon: bool,
    pub auto_update: bool,
    #[serde(default = "default_true")]
    pub on_demand_memory: bool,
    pub dictionary: Vec<DictionaryEntry>,
    pub has_completed_onboarding: bool,
    pub has_shown_model_prompt: bool,
    pub has_imported_v1: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub os: String,
    pub version: String,
    pub setup_notes: Vec<String>,
    pub hotkey_error: Option<String>,
    pub modifier_hotkeys: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InputDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EngineKind {
    Whisper,
    Parakeet,
    TinyAsr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Accelerator {
    None,
    Missing,
    Installed,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelStatus {
    pub id: String,
    pub name: String,
    pub engine: EngineKind,
    pub size_mb: u32,
    pub download_mb: u32,
    pub accelerator_mb: u32,
    pub accelerator: Accelerator,
    pub english_only: bool,
    pub languages: Option<Vec<String>>,
    pub description: String,
    pub speed: f64,
    pub accuracy: f64,
    pub min_ram_gb: u32,
    pub downloaded: bool,
    pub downloading: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub id: String,
    pub downloaded: u64,
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub loaded: Option<String>,
    pub loading: Option<String>,
    #[serde(default)]
    pub worker: Option<String>,
    #[serde(default)]
    pub webviews_reclaimed: usize,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub chip: String,
    pub ram_gb: u32,
    pub cores: usize,
    pub gpu: bool,
    pub summary: String,
    pub performance_tier: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    pub model_id: String,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TtsEngineKind {
    SystemLocal,
    Piper,
    Kokoro,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsModelStatus {
    pub id: String,
    pub name: String,
    pub engine: TtsEngineKind,
    pub size_mb: u32,
    pub language: String,
    pub description: String,
    pub speed: f64,
    pub quality: f64,
    pub min_ram_gb: u32,
    pub requires_gpu: bool,
    pub downloaded: bool,
    pub downloading: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceReport {
    pub device: DeviceInfo,
    pub recommendation: Recommendation,
    pub tts_recommendation: Recommendation,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    pub id: String,
    pub created_at: f64,
    pub transcript: String,
    pub duration_secs: f64,
    pub model: String,
    pub word_count: usize,
    pub audio_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsEntry {
    pub created_at: f64,
    pub word_count: usize,
    pub duration_secs: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(tag = "phase", rename_all = "camelCase")]
pub enum DictationState {
    #[default]
    Idle,
    #[serde(rename_all = "camelCase")]
    Recording {
        started_at_ms: f64,
    },
    Transcribing,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(tag = "phase", rename_all = "camelCase")]
pub enum PillState {
    #[default]
    Idle,
    #[serde(rename_all = "camelCase")]
    Recording {
        started_at_ms: f64,
    },
    Warming,
    Processing {
        message: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PermissionKind {
    Microphone,
    Accessibility,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Permission {
    pub kind: PermissionKind,
    pub granted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub transcripts: usize,
    pub dictionary: usize,
    pub settings: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyAvailable {
    pub transcripts: usize,
    pub dictionary: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyStatus {
    pub available: Option<LegacyAvailable>,
    pub imported: Option<ImportSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub available: bool,
    pub current_version: String,
    pub latest_version: String,
    pub notes: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsVoice {
    pub id: String,
    pub name: String,
    pub language: String,
    pub sample: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsStatus {
    pub speaking: bool,
    pub voice: Option<String>,
    pub text_preview: Option<String>,
}
