use crate::types::{DeviceInfo, EngineKind};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RamTier {
    Lite,
    Standard,
    Heavy,
}

impl RamTier {
    pub fn from_ram(min_ram_gb: u32) -> Self {
        if min_ram_gb <= 2 {
            Self::Lite
        } else if min_ram_gb <= 6 {
            Self::Standard
        } else {
            Self::Heavy
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            Self::Lite => "Lite · ≤2 GB RAM",
            Self::Standard => "Standard · 4–6 GB RAM",
            Self::Heavy => "Heavy · 8+ GB RAM",
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub enum HardwareFit {
    Compatible,
    TooHeavy(String),
}

pub fn assess_hardware_fit(
    device: Option<&DeviceInfo>,
    min_ram_gb: u32,
    size_mb: u32,
    requires_gpu: bool,
) -> HardwareFit {
    let Some(dev) = device else {
        return HardwareFit::Compatible;
    };
    if min_ram_gb > dev.ram_gb {
        return HardwareFit::TooHeavy(format!(
            "Not for your device — needs {min_ram_gb} GB RAM (detected {} GB)",
            dev.ram_gb
        ));
    }
    if requires_gpu && !dev.gpu {
        return HardwareFit::TooHeavy(
            "Not recommended for your device — requires GPU acceleration (CPU mode detected)"
                .into(),
        );
    }
    if !dev.gpu && size_mb >= 1500 {
        return HardwareFit::TooHeavy(format!(
            "Not recommended — {} model runs slowly without a GPU",
            format_model_size(size_mb)
        ));
    }
    HardwareFit::Compatible
}

pub const TYPING_WORDS_PER_MINUTE: usize = 40;

pub const LANGUAGES: &[(&str, &str)] = &[
    ("af", "Afrikaans"),
    ("sq", "Albanian"),
    ("am", "Amharic"),
    ("ar", "Arabic"),
    ("hy", "Armenian"),
    ("as", "Assamese"),
    ("az", "Azerbaijani"),
    ("ba", "Bashkir"),
    ("eu", "Basque"),
    ("be", "Belarusian"),
    ("bn", "Bengali"),
    ("bs", "Bosnian"),
    ("br", "Breton"),
    ("bg", "Bulgarian"),
    ("yue", "Cantonese"),
    ("ca", "Catalan"),
    ("zh", "Chinese"),
    ("hr", "Croatian"),
    ("cs", "Czech"),
    ("da", "Danish"),
    ("nl", "Dutch"),
    ("en", "English"),
    ("et", "Estonian"),
    ("fo", "Faroese"),
    ("fi", "Finnish"),
    ("fr", "French"),
    ("gl", "Galician"),
    ("ka", "Georgian"),
    ("de", "German"),
    ("el", "Greek"),
    ("gu", "Gujarati"),
    ("ht", "Haitian Creole"),
    ("ha", "Hausa"),
    ("haw", "Hawaiian"),
    ("he", "Hebrew"),
    ("hi", "Hindi"),
    ("hu", "Hungarian"),
    ("is", "Icelandic"),
    ("id", "Indonesian"),
    ("it", "Italian"),
    ("ja", "Japanese"),
    ("jw", "Javanese"),
    ("kn", "Kannada"),
    ("kk", "Kazakh"),
    ("km", "Khmer"),
    ("ko", "Korean"),
    ("lo", "Lao"),
    ("la", "Latin"),
    ("lv", "Latvian"),
    ("ln", "Lingala"),
    ("lt", "Lithuanian"),
    ("lb", "Luxembourgish"),
    ("mk", "Macedonian"),
    ("mg", "Malagasy"),
    ("ms", "Malay"),
    ("ml", "Malayalam"),
    ("mt", "Maltese"),
    ("mi", "Maori"),
    ("mr", "Marathi"),
    ("mn", "Mongolian"),
    ("my", "Myanmar"),
    ("ne", "Nepali"),
    ("no", "Norwegian"),
    ("nn", "Nynorsk"),
    ("oc", "Occitan"),
    ("ps", "Pashto"),
    ("fa", "Persian"),
    ("pl", "Polish"),
    ("pt", "Portuguese"),
    ("pa", "Punjabi"),
    ("ro", "Romanian"),
    ("ru", "Russian"),
    ("sa", "Sanskrit"),
    ("sr", "Serbian"),
    ("sn", "Shona"),
    ("sd", "Sindhi"),
    ("si", "Sinhala"),
    ("sk", "Slovak"),
    ("sl", "Slovenian"),
    ("so", "Somali"),
    ("es", "Spanish"),
    ("su", "Sundanese"),
    ("sw", "Swahili"),
    ("sv", "Swedish"),
    ("tl", "Tagalog"),
    ("tg", "Tajik"),
    ("ta", "Tamil"),
    ("tt", "Tatar"),
    ("te", "Telugu"),
    ("th", "Thai"),
    ("bo", "Tibetan"),
    ("tr", "Turkish"),
    ("tk", "Turkmen"),
    ("uk", "Ukrainian"),
    ("ur", "Urdu"),
    ("uz", "Uzbek"),
    ("vi", "Vietnamese"),
    ("cy", "Welsh"),
    ("yi", "Yiddish"),
    ("yo", "Yoruba"),
];

pub fn language_name(code: &str) -> String {
    if code == "auto" {
        return "Detect automatically".into();
    }
    LANGUAGES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, name)| (*name).to_string())
        .unwrap_or_else(|| code.to_uppercase())
}

pub fn engine_label(engine: EngineKind) -> &'static str {
    match engine {
        EngineKind::Parakeet => "Parakeet",
        EngineKind::Whisper => "Whisper",
        EngineKind::TinyAsr => "TinyASR",
    }
}

pub fn provider_name(engine: EngineKind) -> &'static str {
    match engine {
        EngineKind::Parakeet => "NVIDIA",
        EngineKind::Whisper => "OpenAI",
        EngineKind::TinyAsr => "Telegram",
    }
}

pub fn modifier_hotkey_label(key: &str, is_mac: bool) -> Option<&'static str> {
    match key {
        "Fn" => Some("fn"),
        "Command" => Some(if is_mac { "⌘" } else { "Win" }),
        "RightCommand" => Some(if is_mac { "Right ⌘" } else { "Right Win" }),
        "LeftCommand" => Some(if is_mac { "Left ⌘" } else { "Left Win" }),
        "RightOption" => Some(if is_mac { "Right ⌥" } else { "Right Alt" }),
        "LeftOption" => Some(if is_mac { "Left ⌥" } else { "Left Alt" }),
        "RightAlt" => Some(if is_mac { "Right ⌥" } else { "Right Alt" }),
        "LeftAlt" => Some(if is_mac { "Left ⌥" } else { "Left Alt" }),
        "RightControl" => Some(if is_mac { "Right ⌃" } else { "Right Ctrl" }),
        "LeftControl" => Some(if is_mac { "Left ⌃" } else { "Left Ctrl" }),
        "Ctrl" => Some(if is_mac { "⌃" } else { "Ctrl" }),
        _ => None,
    }
}

pub fn hotkey_parts(hotkey: &str, is_mac: bool) -> Vec<String> {
    if let Some(lbl) = modifier_hotkey_label(hotkey, is_mac) {
        return vec![lbl.to_string()];
    }
    hotkey
        .split('+')
        .filter(|s| !s.is_empty())
        .map(|part| match part {
            "Super" | "Cmd" | "Command" => if is_mac { "⌘" } else { "Win" }.to_string(),
            "Ctrl" | "Control" => if is_mac { "⌃" } else { "Ctrl" }.to_string(),
            "Alt" | "Option" => if is_mac { "⌥" } else { "Alt" }.to_string(),
            "Shift" => if is_mac { "⇧" } else { "Shift" }.to_string(),
            "ArrowUp" => "↑".to_string(),
            "ArrowDown" => "↓".to_string(),
            "ArrowLeft" => "←".to_string(),
            "ArrowRight" => "→".to_string(),
            "Escape" => "Esc".to_string(),
            "Backquote" => "`".to_string(),
            "Minus" => "-".to_string(),
            "Equal" => "=".to_string(),
            "Comma" => ",".to_string(),
            "Period" => ".".to_string(),
            "Slash" => "/".to_string(),
            "Semicolon" => ";".to_string(),
            "Quote" => "'".to_string(),
            "BracketLeft" => "[".to_string(),
            "BracketRight" => "]".to_string(),
            "Backslash" => "\\".to_string(),
            other => other.to_string(),
        })
        .collect()
}

pub fn format_languages(english_only: bool, languages: &Option<Vec<String>>) -> String {
    if english_only {
        return "English only".into();
    }
    match languages {
        Some(l) => format!("{} languages", l.len()),
        None => "99 languages".into(),
    }
}

pub fn format_model_size(mb: u32) -> String {
    if mb >= 1000 {
        format!("{:.1} GB", mb as f64 / 1024.0)
    } else {
        format!("{mb} MB")
    }
}

#[allow(dead_code)]
pub fn format_bytes(bytes: u64) -> String {
    let gb = 1024.0_f64.powi(3);
    let mb = 1024.0_f64.powi(2);
    let b = bytes as f64;
    if b >= gb {
        format!("{:.2} GB", b / gb)
    } else if b >= mb {
        format!("{:.0} MB", b / mb)
    } else {
        format!("{} KB", (b / 1024.0).round().max(1.0) as u64)
    }
}

pub fn format_clock(total_seconds: f64) -> String {
    let s = total_seconds.max(0.0).floor() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

pub fn format_duration(total_seconds: f64) -> String {
    let s = total_seconds.max(0.0).round() as u64;
    if s >= 3600 {
        format!("{}h {}m", s / 3600, (s % 3600) / 60)
    } else if s >= 60 {
        format!("{}m {}s", s / 60, s % 60)
    } else {
        format!("{s}s")
    }
}

pub fn format_minutes_saved(minutes: usize) -> String {
    if minutes >= 60 {
        format!("{}h {}m", minutes / 60, minutes % 60)
    } else {
        format!("{minutes} min")
    }
}

pub fn format_number(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub fn speed_tier(score: f64) -> &'static str {
    if score >= 9.0 {
        "Very fast"
    } else if score >= 8.0 {
        "Fast"
    } else if score >= 7.0 {
        "Balanced"
    } else {
        "Slower"
    }
}

pub fn accuracy_tier(score: f64) -> &'static str {
    if score >= 9.0 {
        "Best"
    } else if score >= 8.0 {
        "Great"
    } else if score >= 7.0 {
        "Good"
    } else {
        "Basic"
    }
}

pub fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("{} {noun}", format_number(count))
    } else {
        format!("{} {noun}s", format_number(count))
    }
}

pub fn describe_import(transcripts: usize, dictionary: usize, settings: bool) -> String {
    let mut items = Vec::new();
    if transcripts > 0 {
        items.push(plural(transcripts, "transcription"));
    }
    if dictionary > 0 {
        items.push(plural(dictionary, "dictionary word"));
    }
    if settings {
        items.push("your settings".to_string());
    }
    match items.len() {
        0 => String::new(),
        1 => items[0].clone(),
        2 => format!("{} and {}", items[0], items[1]),
        _ => format!("{}, {} and {}", items[0], items[1], items[2]),
    }
}

pub fn start_of_day_ms(ms: f64) -> f64 {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms));
    let start = js_sys::Date::new_with_year_month_day(
        d.get_full_year(),
        d.get_month() as i32,
        d.get_date() as i32,
    );
    start.get_time()
}

pub fn format_time(ms: f64) -> String {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms));
    let h = d.get_hours();
    let m = d.get_minutes();
    let ampm = if h >= 12 { "PM" } else { "AM" };
    let h12 = match h % 12 {
        0 => 12,
        v => v,
    };
    format!("{h12}:{m:02} {ampm}")
}

pub fn format_day(ms: f64, now_ms: f64) -> String {
    let d_day = start_of_day_ms(ms);
    let t_day = start_of_day_ms(now_ms);
    let days = ((t_day - d_day) / 86_400_000.0).round() as i64;
    if days == 0 {
        return "Today".into();
    }
    if days == 1 {
        return "Yesterday".into();
    }
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms));
    let weekdays = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    if days > 1 && days < 7 {
        return weekdays[d.get_day() as usize % 7].to_string();
    }
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let now_d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(now_ms));
    let month = months[d.get_month() as usize % 12];
    if d.get_full_year() == now_d.get_full_year() {
        format!("{month} {}", d.get_date())
    } else {
        format!("{month} {}, {}", d.get_date(), d.get_full_year())
    }
}

pub fn format_relative(ms: f64, now_ms: f64) -> String {
    let d_day = start_of_day_ms(ms);
    let t_day = start_of_day_ms(now_ms);
    let days = ((t_day - d_day) / 86_400_000.0).round() as i64;
    if days == 0 {
        return format_time(ms);
    }
    if days == 1 {
        return "Yesterday".into();
    }
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms));
    let short_days = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    if days > 1 && days < 7 {
        return short_days[d.get_day() as usize % 7].to_string();
    }
    let short_months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{} {}",
        short_months[d.get_month() as usize % 12],
        d.get_date()
    )
}

pub fn accelerator_from_key(
    code: &str,
    ctrl: bool,
    alt: bool,
    shift: bool,
    meta: bool,
) -> Option<String> {
    if matches!(
        code,
        "ControlLeft"
            | "ControlRight"
            | "ShiftLeft"
            | "ShiftRight"
            | "AltLeft"
            | "AltRight"
            | "MetaLeft"
            | "MetaRight"
    ) {
        return None;
    }
    let mods = held_modifiers(ctrl, alt, shift, meta);
    let key = code
        .strip_prefix("Key")
        .or_else(|| code.strip_prefix("Digit"))
        .unwrap_or(code);
    let is_fn =
        key.starts_with('F') && key[1..].chars().all(|c| c.is_ascii_digit()) && key.len() > 1;
    if mods.is_empty() && !is_fn {
        return None;
    }
    if mods.is_empty() {
        Some(key.to_string())
    } else {
        Some(format!("{mods}+{key}"))
    }
}

pub fn held_modifiers(ctrl: bool, alt: bool, shift: bool, meta: bool) -> String {
    let mut parts = Vec::new();
    if ctrl {
        parts.push("Ctrl");
    }
    if alt {
        parts.push("Alt");
    }
    if shift {
        parts.push("Shift");
    }
    if meta {
        parts.push("Super");
    }
    parts.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sizes_and_numbers() {
        assert_eq!(format_model_size(640), "640 MB");
        assert_eq!(format_model_size(1624), "1.6 GB");
        assert_eq!(format_number(12345), "12,345");
        assert_eq!(format_clock(75.0), "1:15");
        assert_eq!(format_duration(95.0), "1m 35s");
    }

    #[test]
    fn builds_accelerators_like_frontend_spec() {
        assert_eq!(
            accelerator_from_key("ShiftLeft", false, false, true, false),
            None
        );
        assert_eq!(
            accelerator_from_key("KeyA", false, false, false, false),
            None
        );
        assert_eq!(
            accelerator_from_key("Space", true, false, true, false),
            Some("Ctrl+Shift+Space".into())
        );
        assert_eq!(
            accelerator_from_key("F5", false, false, false, false),
            Some("F5".into())
        );
        assert_eq!(
            modifier_hotkey_label("RightControl", false),
            Some("Right Ctrl")
        );
        assert_eq!(modifier_hotkey_label("RightControl", true), Some("Right ⌃"));
        assert_eq!(modifier_hotkey_label("RightAlt", false), Some("Right Alt"));
    }
}
