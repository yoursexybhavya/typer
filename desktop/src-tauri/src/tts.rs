//! Offline local Text-to-Speech controller (macOS `say`, Windows SAPI, Linux `espeak-ng`/`spd-say`).

use std::{
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::LockExt;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TtsVoice {
    pub id: String,
    pub name: String,
    pub language: String,
    pub sample: String,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TtsStatus {
    pub speaking: bool,
    pub voice: Option<String>,
    pub text_preview: Option<String>,
}

#[derive(Default)]
struct TtsState {
    generation: u64,
    active_child: Option<Child>,
    status: TtsStatus,
}

#[derive(Clone, Default)]
pub struct TtsController {
    inner: Arc<Mutex<TtsState>>,
}

impl TtsController {
    pub fn status(&self) -> TtsStatus {
        self.inner.lock_unpoisoned().status.clone()
    }

    pub fn speak(
        &self,
        app: &AppHandle,
        text: &str,
        voice: Option<&str>,
        rate: f64,
    ) -> Result<TtsStatus, String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err("Enter some text to speak".into());
        }
        let clean_voice = voice.map(str::trim).filter(|v| !v.is_empty());
        let wpm = rate_to_wpm(rate);
        let child = spawn_speak_process(trimmed, clean_voice, wpm)?;

        let generation = {
            let mut guard = self.inner.lock_unpoisoned();
            if let Some(mut old) = guard.active_child.take() {
                let _ = old.kill();
                let _ = old.wait();
            }
            guard.generation += 1;
            guard.active_child = Some(child);
            guard.status = TtsStatus {
                speaking: true,
                voice: clean_voice.map(str::to_string),
                text_preview: Some(preview_text(trimmed)),
            };
            guard.generation
        };

        let _ = app.emit("tts-changed", ());

        let controller = self.clone();
        let app = app.clone();
        std::thread::Builder::new()
            .name("tts-waiter".into())
            .spawn(move || {
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(80));
                    let finished = {
                        let mut guard = controller.inner.lock_unpoisoned();
                        if guard.generation != generation {
                            return;
                        }
                        match guard.active_child.as_mut() {
                            Some(child) => match child.try_wait() {
                                Ok(Some(_)) | Err(_) => {
                                    guard.active_child = None;
                                    guard.status = TtsStatus::default();
                                    true
                                }
                                Ok(None) => false,
                            },
                            None => {
                                guard.status = TtsStatus::default();
                                true
                            }
                        }
                    };
                    if finished {
                        let _ = app.emit("tts-changed", ());
                        return;
                    }
                }
            })
            .map_err(|e| format!("Couldn't monitor speech playback: {e}"))?;

        Ok(self.status())
    }

    pub fn stop(&self, app: &AppHandle) -> Result<(), String> {
        let mut guard = self.inner.lock_unpoisoned();
        guard.generation += 1;
        if let Some(mut child) = guard.active_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        guard.status = TtsStatus::default();
        drop(guard);
        let _ = app.emit("tts-changed", ());
        Ok(())
    }
}

pub fn list_voices() -> Result<Vec<TtsVoice>, String> {
    #[cfg(target_os = "macos")]
    {
        let out = Command::new("/usr/bin/say")
            .args(["-v", "?"])
            .output()
            .map_err(|e| format!("Couldn't list macOS voices: {e}"))?;
        if !out.status.success() {
            return Err("macOS `say` failed to list voices".into());
        }
        let stdout = String::from_utf8_lossy(&out.stdout);
        Ok(parse_macos_say_voices(&stdout))
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let script = "Add-Type -AssemblyName System.Speech; (New-Object System.Speech.Synthesis.SpeechSynthesizer).GetInstalledVoices() | ForEach-Object { $v = $_.VoiceInfo; Write-Output ($v.Name + '|' + $v.Culture.Name + '|' + $v.Description) }";
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Couldn't list Windows voices: {e}"))?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        return Ok(stdout
            .lines()
            .filter_map(|line| {
                let mut parts = line.splitn(3, '|');
                let name = parts.next()?.trim();
                let lang = parts.next().unwrap_or("en-US").trim();
                let sample = parts.next().unwrap_or("").trim();
                if name.is_empty() {
                    return None;
                }
                Some(TtsVoice {
                    id: name.to_string(),
                    name: name.to_string(),
                    language: lang.to_string(),
                    sample: sample.to_string(),
                })
            })
            .collect());
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let out = Command::new("espeak-ng")
            .arg("--voices")
            .output()
            .or_else(|_| Command::new("espeak").arg("--voices").output())
            .map_err(|e| format!("Install `espeak-ng` for offline text-to-speech: {e}"))?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        Ok(stdout
            .lines()
            .skip(1)
            .filter_map(|line| {
                let cols: Vec<_> = line.split_whitespace().collect();
                if cols.len() < 4 {
                    return None;
                }
                let lang = cols[1].to_string();
                let name = cols[3].to_string();
                Some(TtsVoice {
                    id: name.clone(),
                    name,
                    language: lang,
                    sample: String::new(),
                })
            })
            .collect())
    }
}

pub fn export_audio(
    text: &str,
    voice: Option<&str>,
    rate: f64,
    output_dir: &Path,
    custom_path: Option<&Path>,
) -> Result<PathBuf, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("Enter some text to export".into());
    }
    let target = resolve_export_path(output_dir, custom_path)?;
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let clean_voice = voice.map(str::trim).filter(|v| !v.is_empty());
    let wpm = rate_to_wpm(rate);

    #[cfg(target_os = "macos")]
    {
        let mut cmd = Command::new("/usr/bin/say");
        if let Some(v) = clean_voice {
            cmd.args(["-v", v]);
        }
        cmd.args(["-r", &wpm.to_string()]);
        cmd.arg("-o").arg(&target);
        if target
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("wav"))
        {
            cmd.arg("--data-format=LEI16@22050");
        }
        cmd.arg("--").arg(trimmed);
        let status = cmd
            .status()
            .map_err(|e| format!("Couldn't export TTS audio: {e}"))?;
        if !status.success() {
            return Err("macOS `say` failed to export audio".into());
        }
        Ok(target)
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let escaped_text = trimmed.replace('\'', "''");
        let escaped_path = target.to_string_lossy().replace('\'', "''");
        let voice_stmt = clean_voice
            .map(|v| format!("$s.SelectVoice('{}'); ", v.replace('\'', "''")))
            .unwrap_or_default();
        let sapi_rate = ((rate.clamp(0.5, 2.0) - 1.0) * 6.0).round() as i32;
        let script = format!(
            "Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; {voice_stmt}$s.Rate = {sapi_rate}; $s.SetOutputToWaveFile('{escaped_path}'); $s.Speak('{escaped_text}'); $s.Dispose()"
        );
        let status = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("Couldn't export TTS audio: {e}"))?;
        if !status.success() {
            return Err("Windows SpeechSynthesizer export failed".into());
        }
        return Ok(target);
    }

    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let mut cmd = Command::new("espeak-ng");
        if let Some(v) = clean_voice {
            cmd.args(["-v", v]);
        }
        cmd.args(["-s", &wpm.to_string(), "-w"]);
        cmd.arg(&target);
        cmd.arg(trimmed);
        let status = cmd
            .status()
            .map_err(|e| format!("Couldn't export TTS audio with espeak-ng: {e}"))?;
        if !status.success() {
            return Err("espeak-ng failed to export audio".into());
        }
        Ok(target)
    }
}

fn spawn_speak_process(text: &str, voice: Option<&str>, wpm: u32) -> Result<Child, String> {
    #[cfg(target_os = "macos")]
    {
        let mut cmd = Command::new("/usr/bin/say");
        if let Some(v) = voice {
            cmd.args(["-v", v]);
        }
        cmd.args(["-r", &wpm.to_string(), "--", text]);
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Couldn't start speech synthesis: {e}"))
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let escaped = text.replace('\'', "''");
        let voice_stmt = voice
            .map(|v| format!("$s.SelectVoice('{}'); ", v.replace('\'', "''")))
            .unwrap_or_default();
        let sapi_rate = (((wpm as f64 / 180.0) - 1.0) * 6.0).round() as i32;
        let script = format!(
            "Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; {voice_stmt}$s.Rate = {sapi_rate}; $s.Speak('{escaped}')"
        );
        Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Couldn't start Windows speech synthesis: {e}"))
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let mut cmd = Command::new("espeak-ng");
        if let Some(v) = voice {
            cmd.args(["-v", v]);
        }
        cmd.args(["-s", &wpm.to_string(), text]);
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Install `espeak-ng` for offline text-to-speech: {e}"))
    }
}

pub fn rate_to_wpm(rate: f64) -> u32 {
    let clamped = if rate.is_finite() {
        rate.clamp(0.5, 2.0)
    } else {
        1.0
    };
    (clamped * 180.0).round() as u32
}

fn preview_text(text: &str) -> String {
    let mut chars = text.chars();
    let head: String = chars.by_ref().take(64).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

fn resolve_export_path(output_dir: &Path, custom: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(path) = custom.filter(|p| !p.as_os_str().is_empty()) {
        return Ok(path.to_path_buf());
    }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    Ok(output_dir.join(format!("typer-tts-{ts}.wav")))
}

/// Parses `say -v '?'` lines like `Samantha            en_US    # Hello, my name is Samantha.`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn parse_macos_say_voices(output: &str) -> Vec<TtsVoice> {
    output
        .lines()
        .filter_map(|line| {
            let (left, sample) = line.split_once('#').unwrap_or((line, ""));
            let trimmed = left.trim();
            if trimmed.is_empty() {
                return None;
            }
            let split_idx = trimmed.rfind(char::is_whitespace)?;
            let name = trimmed[..split_idx].trim();
            let language = trimmed[split_idx..].trim().replace('_', "-");
            if name.is_empty() || language.is_empty() {
                return None;
            }
            Some(TtsVoice {
                id: name.to_string(),
                name: name.to_string(),
                language,
                sample: sample.trim().to_string(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_macos_say_voice_lines() {
        let raw = "\
Daniel              en_GB    # Hello, my name is Daniel.
Good News           en_US    # Congratulations you just won the sweepstakes
Lekha               hi_IN    # नमस्ते, मेरा नाम लेखा है।
Samantha            en_US    # Hello! I am Samantha.
";
        let voices = parse_macos_say_voices(raw);
        assert_eq!(voices.len(), 4);
        assert_eq!(voices[0].name, "Daniel");
        assert_eq!(voices[0].language, "en-GB");
        assert_eq!(voices[1].name, "Good News");
        assert_eq!(voices[1].language, "en-US");
        assert_eq!(voices[2].language, "hi-IN");
    }

    #[test]
    fn clamps_rate_to_safe_wpm_bounds() {
        assert_eq!(rate_to_wpm(0.1), 90);
        assert_eq!(rate_to_wpm(1.0), 180);
        assert_eq!(rate_to_wpm(5.0), 360);
        assert_eq!(rate_to_wpm(f64::NAN), 180);
    }

    #[test]
    fn builds_default_wav_export_path() {
        let p = resolve_export_path(Path::new("/tmp/tts"), None).unwrap();
        assert!(p.starts_with("/tmp/tts"));
        assert_eq!(p.extension().and_then(|e| e.to_str()), Some("wav"));
    }
}
