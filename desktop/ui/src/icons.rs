use leptos::prelude::*;

use crate::format::{engine_label, provider_name};
use crate::types::EngineKind;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BrandKind {
    Nvidia,
    OpenAi,
    TinyAsr,
    ElevenLabs,
    Cartesia,
    Google,
    MiniMax,
    Kokoro,
    Piper,
    HuggingFace,
    AppleSystem,
}

impl From<EngineKind> for BrandKind {
    fn from(value: EngineKind) -> Self {
        match value {
            EngineKind::Parakeet => Self::Nvidia,
            EngineKind::Whisper => Self::OpenAi,
            EngineKind::TinyAsr => Self::TinyAsr,
        }
    }
}

pub fn brand_meta(brand: BrandKind) -> (&'static str, &'static str, &'static str, &'static str) {
    match brand {
        BrandKind::Nvidia => (
            "NVIDIA",
            r##"<rect x="2" y="2" width="20" height="20" rx="5" fill="#76B900"/><path d="M5.5 12.2c2.2-3.4 5.7-4.8 9.7-4.1 1.7.3 2.8 1 3.3 2-1.2-.8-2.6-1.1-4.3-.9-2.7.3-4.8 1.6-6 3.5 1.1 1.7 3.1 2.9 5.6 3.1 1.8.1 3.3-.4 4.5-1.3-.5 1.6-2.1 2.7-4.5 2.9-3.6.3-6.8-1.4-8.3-5.2Z" fill="#FFFFFF"/><path d="M9.4 12.3c.7-1.2 2-2 3.8-2.1 1.3-.1 2.4.4 3.1 1.1-.8-.3-1.8-.4-2.7-.2-1.1.3-2 .9-2.5 1.7.5.8 1.4 1.3 2.5 1.3.9 0 1.7-.3 2.3-.8-.3 1-1.2 1.7-2.6 1.8-1.7.1-3.2-.8-3.9-2.8Z" fill="#FFFFFF"/><circle cx="13.2" cy="12.2" r="1" fill="#FFFFFF"/>"##,
            "text-[#76B900]",
            "border-[#76B900]/30 bg-[#76B900]/12 text-[#76B900]",
        ),
        BrandKind::OpenAi => (
            "OpenAI",
            r##"<path d="M22.28 9.82a5.98 5.98 0 0 0-.51-4.91 6.05 6.05 0 0 0-6.51-2.9A6.07 6.07 0 0 0 4.98 4.18a5.98 5.98 0 0 0-4 2.9 6.05 6.05 0 0 0 .74 7.1 5.98 5.98 0 0 0 .51 4.91 6.05 6.05 0 0 0 6.51 2.9A5.98 5.98 0 0 0 13.26 24a6.06 6.06 0 0 0 5.77-4.2 5.99 5.99 0 0 0 4-2.9 6.06 6.06 0 0 0-.75-7.08ZM13.26 22.43a4.48 4.48 0 0 1-2.88-1.04l.14-.08 4.78-2.76a.8.8 0 0 0 .39-.68v-6.74l2.02 1.17a.07.07 0 0 1 .04.05v5.58a4.5 4.5 0 0 1-4.49 4.5Zm-9.66-4.13a4.47 4.47 0 0 1-.54-3.01l.14.09 4.78 2.75c.24.14.55.14.79 0l5.84-3.37v2.33a.08.08 0 0 1-.03.06l-4.84 2.79a4.5 4.5 0 0 1-6.14-1.64ZM2.34 7.9a4.49 4.49 0 0 1 2.37-1.97V11.6a.77.77 0 0 0 .39.68l5.81 3.35-2.02 1.17a.08.08 0 0 1-.07 0l-4.83-2.79A4.5 4.5 0 0 1 2.34 7.87Zm16.6 3.86-5.84-3.39 2.02-1.16a.08.08 0 0 1 .07 0l4.83 2.79a4.49 4.49 0 0 1-.68 8.1v-5.67a.79.79 0 0 0-.41-.67Zm2.01-3.02-.14-.09-4.77-2.78a.78.78 0 0 0-.79 0L9.41 9.23V6.9a.07.07 0 0 1 .03-.06l4.83-2.79a4.5 4.5 0 0 1 6.68 4.66ZM8.31 12.86l-2.02-1.16a.08.08 0 0 1-.04-.06V6.07a4.5 4.5 0 0 1 7.38-3.45l-.14.08-4.78 2.76a.8.8 0 0 0-.39.68Zm1.1-2.37 2.6-1.5 2.6 1.5v3l-2.6 1.5-2.6-1.5Z" fill="currentColor"/>"##,
            "text-ink",
            "border-line bg-surface-sunken text-ink-secondary",
        ),
        BrandKind::TinyAsr => (
            "Telegram",
            r##"<circle cx="12" cy="12" r="10.5" fill="#26A5E4"/><path d="M16.95 8.12 6.86 12.01c-.69.28-.68.67-.13.84l2.58.8 5.99-3.78c.28-.17.54-.08.33.11l-4.85 4.38-.18 2.67c.26 0 .38-.12.53-.26l1.26-1.22 2.61 1.93c.48.27.83.13.95-.45l1.72-8.09c.18-.7-.27-1.02-.72-.82Z" fill="#FFFFFF"/>"##,
            "text-[#26A5E4]",
            "border-[#26A5E4]/30 bg-[#26A5E4]/12 text-[#26A5E4]",
        ),
        BrandKind::ElevenLabs => (
            "ElevenLabs",
            r##"<rect x="6.5" y="4" width="3.5" height="16" rx="1.2" fill="currentColor"/><rect x="14" y="4" width="3.5" height="16" rx="1.2" fill="currentColor"/>"##,
            "text-ink",
            "border-line bg-surface-sunken text-ink",
        ),
        BrandKind::Cartesia => (
            "Cartesia",
            r##"<path d="M4 12c2.5-5 5.5-5 8 0s5.5 5 8 0" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/><circle cx="6" cy="12" r="2" fill="currentColor"/><circle cx="18" cy="12" r="2" fill="currentColor"/>"##,
            "text-[#A855F7]",
            "border-[#A855F7]/30 bg-[#A855F7]/12 text-[#A855F7]",
        ),
        BrandKind::Google => (
            "Google",
            r##"<path d="M21.35 11.1H12v3.7h5.35c-.45 2.4-2.55 3.9-5.35 3.9a6.4 6.4 0 1 1 4.25-11.2l2.6-2.6A10 10 0 1 0 12 22c5.52 0 9.65-3.85 9.65-9.35 0-.55-.08-1.08-.3-1.55Z" fill="currentColor"/>"##,
            "text-[#4285F4]",
            "border-[#4285F4]/30 bg-[#4285F4]/12 text-[#4285F4]",
        ),
        BrandKind::MiniMax => (
            "MiniMax",
            r##"<path d="M4 17V7l4.5 5L12 7l3.5 5L20 7v10" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"/>"##,
            "text-[#F97316]",
            "border-[#F97316]/30 bg-[#F97316]/12 text-[#F97316]",
        ),
        BrandKind::Kokoro => (
            "Kokoro",
            r##"<path d="M12 20.5s-7-4.35-7-9.7a4.3 4.3 0 0 1 7-3.35A4.3 4.3 0 0 1 19 10.8c0 5.35-7 9.7-7 9.7Z" fill="currentColor"/>"##,
            "text-[#EC4899]",
            "border-[#EC4899]/30 bg-[#EC4899]/12 text-[#EC4899]",
        ),
        BrandKind::Piper => (
            "Rhasspy Piper",
            r##"<path d="M5 17V7l7 5 7-5v10" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="12" cy="17" r="2" fill="currentColor"/>"##,
            "text-[#22C55E]",
            "border-[#22C55E]/30 bg-[#22C55E]/12 text-[#22C55E]",
        ),
        BrandKind::HuggingFace => (
            "Open Weights",
            r##"<circle cx="12" cy="12" r="9.5" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="9.2" cy="10.2" r="1.2" fill="currentColor"/><circle cx="14.8" cy="10.2" r="1.2" fill="currentColor"/><path d="M8.5 14.5c1 1.5 2.2 2.2 3.5 2.2s2.5-.7 3.5-2.2" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"##,
            "text-[#FACC15]",
            "border-[#FACC15]/30 bg-[#FACC15]/12 text-[#FACC15]",
        ),
        BrandKind::AppleSystem => (
            "System Local",
            r##"<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5" fill="currentColor"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"##,
            "text-accent-ink",
            "border-accent-ink/30 bg-accent-soft text-accent-ink",
        ),
    }
}

/// Shared brand vector mark usable for both STT and TTS providers.
#[component]
pub fn BrandLogo(
    brand: BrandKind,
    #[prop(default = 16)] size: u32,
    #[prop(default = false)] tile: bool,
) -> impl IntoView {
    let (title, inner, color_cls, tile_cls) = brand_meta(brand);
    let svg = view! {
        <svg
            width=size
            height=size
            viewBox="0 0 24 24"
            aria-label=title
            class=format!("shrink-0 {color_cls}")
            inner_html=inner
        />
    };
    if tile {
        let box_px = size + 12;
        view! {
            <span
                title=title
                class=format!("grid shrink-0 place-items-center rounded-control border {tile_cls}")
                style=format!("width:{box_px}px;height:{box_px}px;")
            >
                {svg}
            </span>
        }
        .into_any()
    } else {
        svg.into_any()
    }
}

/// Recognizable vector mark for each STT model creator (NVIDIA, OpenAI, TinyASR).
#[component]
pub fn ProviderLogo(
    engine: EngineKind,
    #[prop(default = 16)] size: u32,
    #[prop(default = false)] tile: bool,
) -> impl IntoView {
    view! { <BrandLogo brand=BrandKind::from(engine) size=size tile=tile /> }
}

/// Compact pill identifying the model creator (and optionally engine family).
#[component]
pub fn ProviderBadge(
    engine: EngineKind,
    #[prop(default = false)] with_engine: bool,
) -> impl IntoView {
    let brand = BrandKind::from(engine);
    let (_, _, _, badge_cls) = brand_meta(brand);
    let text = if with_engine && provider_name(engine) != engine_label(engine) {
        format!("{} · {}", provider_name(engine), engine_label(engine))
    } else {
        provider_name(engine).to_string()
    };
    view! {
        <span class=format!("inline-flex h-5.5 items-center gap-1.5 rounded-full border px-2 type-caption font-medium {badge_cls}")>
            <BrandLogo brand=brand size=11 />
            <span>{text}</span>
        </span>
    }
}

/// The Swiss T. mark requested by the user: clean white squircle with bold black T and period dot (no green slash line).
#[component]
pub fn LogoMark(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 140 140" fill="none" aria-hidden="true" class=format!("shrink-0 {class}")>
            <rect width="140" height="140" rx="34" fill="#FFFFFF" />
            <rect x="1.5" y="1.5" width="137" height="137" rx="32.5" stroke="#E4E4E7" stroke-width="1.5" />
            <path d="M34 38H106V52H78V104H62V52H34V38Z" fill="#0A0A0A" />
            <circle cx="96" cy="94" r="9" fill="#0A0A0A" />
        </svg>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Dashboard,
    History,
    Dictionary,
    Statistics,
    Models,
    Tts,
    Settings,
    ArrowRight,
    ArrowLeft,
    ArrowDown,
    ArrowUpRight,
    Check,
    Copy,
    Play,
    Pause,
    Square,
    Mic,
    AudioLines,
    Clock,
    Hash,
    Sparkles,
    Cpu,
    Laptop,
    Search,
    Trash,
    Pencil,
    Plus,
    X,
    RotateCw,
    Zap,
    FolderOpen,
    Globe,
    Hand,
    Command,
    Shield,
    Sun,
    Moon,
    Monitor,
    Keyboard,
    PanelBottom,
    ClipboardCheck,
    Wand,
    RefreshCw,
    CalendarDays,
    TrendingUp,
    Star,
    ChevronDown,
    ChevronsUpDown,
    Power,
    TriangleAlert,
    Lock,
    Feather,
    Download,
    ClipboardPaste,
    Repeat,
    Timer,
    TypeIcon,
}

#[component]
pub fn Icon(
    kind: IconKind,
    #[prop(default = 16)] size: u32,
    #[prop(optional, into)] class: Signal<String>,
) -> impl IntoView {
    let paths: &'static str = match kind {
        IconKind::Dashboard => {
            r#"<rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="3" rx="1"/><rect width="7" height="7" x="14" y="14" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/>"#
        }
        IconKind::History => {
            r#"<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/>"#
        }
        IconKind::Dictionary => {
            r#"<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="m8 13 4-7 4 7"/><path d="M9.1 11h5.7"/>"#
        }
        IconKind::Statistics => {
            r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M18 17V9"/><path d="M13 17V5"/><path d="M8 17v-3"/>"#
        }
        IconKind::Models | IconKind::Cpu => {
            r#"<rect width="16" height="16" x="4" y="4" rx="2"/><rect width="6" height="6" x="9" y="9" rx="1"/><path d="M15 2v2"/><path d="M15 20v2"/><path d="M2 15h2"/><path d="M2 9h2"/><path d="M20 15h2"/><path d="M20 9h2"/><path d="M9 2v2"/><path d="M9 20v2"/>"#
        }
        IconKind::Tts => {
            r#"<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/>"#
        }
        IconKind::Settings => {
            r#"<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/>"#
        }
        IconKind::ArrowRight => r#"<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>"#,
        IconKind::ArrowLeft => r#"<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>"#,
        IconKind::ArrowDown => r#"<path d="M12 5v14"/><path d="m19 12-7 7-7-7"/>"#,
        IconKind::ArrowUpRight => r#"<path d="M7 7h10v10"/><path d="M7 17 17 7"/>"#,
        IconKind::Check => r#"<path d="M20 6 9 17l-5-5"/>"#,
        IconKind::Copy => {
            r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#
        }
        IconKind::Play => r#"<polygon points="6 3 20 12 6 21 6 3"/>"#,
        IconKind::Pause => {
            r#"<rect x="14" y="4" width="4" height="16" rx="1"/><rect x="6" y="4" width="4" height="16" rx="1"/>"#
        }
        IconKind::Square => r#"<rect width="14" height="14" x="5" y="5" rx="2"/>"#,
        IconKind::Mic => {
            r#"<path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/><line x1="12" x2="12" y1="19" y2="22"/>"#
        }
        IconKind::AudioLines => {
            r#"<path d="M2 10v3"/><path d="M6 6v11"/><path d="M10 3v18"/><path d="M14 8v7"/><path d="M18 5v13"/><path d="M22 10v3"/>"#
        }
        IconKind::Clock => {
            r#"<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>"#
        }
        IconKind::Hash => {
            r#"<line x1="4" x2="20" y1="9" y2="9"/><line x1="4" x2="20" y1="15" y2="15"/><line x1="10" x2="8" y1="3" y2="21"/><line x1="16" x2="14" y1="3" y2="21"/>"#
        }
        IconKind::Sparkles => {
            r#"<path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/>"#
        }
        IconKind::Laptop => {
            r#"<path d="M20 16V7a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v9m16 0H4m16 0 1.28 2.55a1 1 0 0 1-.9 1.45H3.62a1 1 0 0 1-.9-1.45L4 16"/>"#
        }
        IconKind::Search => r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>"#,
        IconKind::Trash => {
            r#"<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/>"#
        }
        IconKind::Pencil => r#"<path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/>"#,
        IconKind::Plus => r#"<path d="M5 12h14"/><path d="M12 5v14"/>"#,
        IconKind::X => r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"#,
        IconKind::RotateCw | IconKind::RefreshCw => {
            r#"<path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/>"#
        }
        IconKind::Zap => {
            r#"<path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z"/>"#
        }
        IconKind::FolderOpen => {
            r#"<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/>"#
        }
        IconKind::Globe => {
            r#"<circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/>"#
        }
        IconKind::Hand => {
            r#"<path d="M18 11V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2"/><path d="M14 10V4a2 2 0 0 0-2-2a2 2 0 0 0-2 2v2"/><path d="M10 10.5V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2v8"/><path d="M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6a2 2 0 0 1 2.83-2.82L7 15"/>"#
        }
        IconKind::Command => {
            r#"<path d="M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3"/>"#
        }
        IconKind::Shield => {
            r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/>"#
        }
        IconKind::Sun => {
            r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>"#
        }
        IconKind::Moon => r#"<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>"#,
        IconKind::Monitor => {
            r#"<rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/>"#
        }
        IconKind::Keyboard => {
            r#"<rect width="20" height="16" x="2" y="4" rx="2"/><path d="M6 8h.01"/><path d="M10 8h.01"/><path d="M14 8h.01"/><path d="M18 8h.01"/><path d="M8 12h.01"/><path d="M12 12h.01"/><path d="M16 12h.01"/><path d="M7 16h10"/>"#
        }
        IconKind::PanelBottom => {
            r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 15h18"/>"#
        }
        IconKind::ClipboardCheck => {
            r#"<rect width="8" height="4" x="8" y="2" rx="1" ry="1"/><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><path d="m9 14 2 2 4-4"/>"#
        }
        IconKind::Wand => {
            r#"<path d="M15 4V2"/><path d="M15 16v-2"/><path d="M8 9h2"/><path d="M20 9h2"/><path d="M17.8 11.8 19 13"/><path d="M15 9h.01"/><path d="M17.8 6.2 19 5"/><path d="m3 21 9-9"/><path d="M12.2 6.2 11 5"/>"#
        }
        IconKind::CalendarDays => {
            r#"<rect width="18" height="18" x="3" y="4" rx="2"/><path d="M16 2v4"/><path d="M8 2v4"/><path d="M3 10h18"/>"#
        }
        IconKind::TrendingUp => {
            r#"<polyline points="22 7 13.5 15.5 8.5 10.5 2 17"/><polyline points="16 7 22 7 22 13"/>"#
        }
        IconKind::Star => {
            r#"<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>"#
        }
        IconKind::ChevronDown => r#"<path d="m6 9 6 6 6-6"/>"#,
        IconKind::ChevronsUpDown => r#"<path d="m7 15 5 5 5-5"/><path d="m7 9 5-5 5 5"/>"#,
        IconKind::Power => r#"<path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/>"#,
        IconKind::TriangleAlert => {
            r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/>"#
        }
        IconKind::Lock => {
            r#"<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>"#
        }
        IconKind::Feather => {
            r#"<path d="M12.67 19a2 2 0 0 0 1.416-.588l6.154-6.172a6 6 0 0 0-8.49-8.49L5.586 9.914A2 2 0 0 0 5 11.328V18a1 1 0 0 0 1 1z"/><path d="M16 8 2 22"/><path d="M17.5 15H9"/>"#
        }
        IconKind::Download => {
            r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/>"#
        }
        IconKind::ClipboardPaste => {
            r#"<path d="M15 2H9a1 1 0 0 0-1 1v2c0 .6.4 1 1 1h6c.6 0 1-.4 1-1V3c0-.6-.4-1-1-1Z"/><path d="M8 4H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2M16 4h2a2 2 0 0 1 2 2v2M11 14h10"/><path d="m17 10 4 4-4 4"/>"#
        }
        IconKind::Repeat => {
            r#"<path d="m17 2 4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/>"#
        }
        IconKind::Timer => {
            r#"<line x1="10" x2="14" y1="2" y2="2"/><line x1="12" x2="15" y1="14" y2="11"/><circle cx="12" cy="14" r="8"/>"#
        }
        IconKind::TypeIcon => {
            r#"<polyline points="4 7 4 4 20 4 20 7"/><line x1="9" x2="15" y1="20" y2="20"/><line x1="12" x2="12" y1="4" y2="20"/>"#
        }
    };

    view! {
        <svg
            width=size
            height=size
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            class=move || format!("shrink-0 {}", class.get())
            inner_html=paths
        />
    }
}
