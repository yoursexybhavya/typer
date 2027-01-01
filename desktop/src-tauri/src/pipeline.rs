//! Audio in, cleaned-up text out: shared by dictation and file transcription.

use std::{
    fmt,
    path::{Path, PathBuf},
};

use tauri::{AppHandle, Emitter, Manager};

use crate::{
    AppState, LockExt,
    history::{self, HistoryItem},
    media, models, text, worker,
};

#[derive(Debug)]
pub enum Error {
    NoModel,
    ModelLoad(String),
    Transcribe(String),
    NoSpeech,
}

impl Error {
    /// Short message for the pill and the UI.
    pub fn message(&self) -> &'static str {
        match self {
            Error::NoModel => "No model selected",
            Error::ModelLoad(_) => "Model load failed",
            Error::Transcribe(_) => "Transcription failed",
            Error::NoSpeech => "No speech detected",
        }
    }

    /// The underlying engine error, for logs and the Transcribe Audio screen.
    pub fn detail(&self) -> Option<&str> {
        match self {
            Error::ModelLoad(e) | Error::Transcribe(e) => Some(e),
            Error::NoModel | Error::NoSpeech => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.detail() {
            Some(detail) => write!(f, "{}: {detail}", self.message()),
            None => f.write_str(self.message()),
        }
    }
}

impl std::error::Error for Error {}

/// A temporary 16 kHz WAV passed to the ephemeral worker. It is removed on every
/// return path, including cancellation and native engine errors.
struct WorkerAudio {
    path: PathBuf,
}

impl WorkerAudio {
    fn new(samples: &[f32]) -> Result<Self, Error> {
        let path =
            std::env::temp_dir().join(format!("typer-speech-worker-{}.wav", uuid::Uuid::new_v4()));
        media::write_wav(&path, samples).map_err(|error| {
            Error::Transcribe(format!("Couldn't prepare worker audio: {error}"))
        })?;
        Ok(Self { path })
    }
}

impl Drop for WorkerAudio {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn worker_error(failure: worker::WorkerFailure) -> Error {
    match failure.kind {
        "model_load" => Error::ModelLoad(failure.message),
        "cancelled" => Error::Transcribe("Transcription cancelled".into()),
        _ => Error::Transcribe(failure.message),
    }
}

/// Transcribes 16 kHz mono audio with the selected model, saves the recording
/// and the result to history, and returns the history item.
///
/// `on_warming` is called with `true` before the model starts loading and
/// `false` once it is done, whether or not loading succeeded. With on-demand
/// memory enabled, the model is loaded only by the short-lived worker process;
/// the persistent GUI process never initializes a speech engine.
pub fn run(
    app: &AppHandle,
    samples: &[f32],
    duration_secs: f64,
    on_warming: impl Fn(bool),
) -> Result<HistoryItem, Error> {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let model = models::find(&settings.selected_model)
        .filter(|m| state.models.is_downloaded(m.id))
        .ok_or(Error::NoModel)?;

    let raw = if settings.on_demand_memory {
        // Clear any old in-process warm model, but do not cancel the pre-warm
        // worker which is about to receive this recording.
        state.unload_in_process_model(app);
        on_warming(true);
        let result = (|| {
            let audio = WorkerAudio::new(samples)?;
            state
                .workers
                .transcribe(model, state.models.dir(), &audio.path, &settings.language)
                .map_err(worker_error)
        })();
        on_warming(false);
        let _ = app.emit("engine-changed", ());
        result?
    } else {
        if state.engine.lock_unpoisoned().loaded_model() != Some(model.id) {
            on_warming(true);
            let loaded = state.ensure_model_loaded(app, model);
            on_warming(false);
            loaded.map_err(Error::ModelLoad)?;
        }

        let result = {
            let mut engine = state.engine.lock_unpoisoned();
            if engine.loaded_model() != Some(model.id) {
                Err(Error::ModelLoad(
                    "Model was unloaded before transcription".into(),
                ))
            } else {
                engine
                    .transcribe(samples, &settings.language)
                    .map_err(Error::Transcribe)
            }
        };
        result?
    };

    let text = text::process(
        &raw,
        &text::Options {
            auto_edit: settings.auto_edit,
            smart_trailing_punctuation: settings.smart_trailing_punctuation,
            dictionary: &settings.dictionary,
        },
    );
    if text.is_empty() {
        return Err(Error::NoSpeech);
    }

    // The WAV is written without holding the history lock, so the UI can still
    // read history meanwhile.
    let recordings_dir = state
        .history
        .lock_unpoisoned()
        .recordings_dir()
        .to_path_buf();
    let audio_path = save_recording(&recordings_dir, samples);
    let added = state
        .history
        .lock_unpoisoned()
        .add(&text, duration_secs, model.name, audio_path);
    let _ = app.emit("history-changed", ());

    // Saving is best effort: the text is still returned if the disk write failed.
    let item = match added {
        Ok(item) => item,
        Err(e) => {
            eprintln!("[history] couldn't save transcript: {e}");
            None
        }
    };
    Ok(item.unwrap_or_else(|| HistoryItem {
        id: String::new(),
        created_at: history::now_ms(),
        word_count: text.split_whitespace().count(),
        transcript: text,
        duration_secs,
        model: model.name.into(),
        audio_path: None,
    }))
}

fn save_recording(dir: &Path, samples: &[f32]) -> Option<PathBuf> {
    let path = dir.join(format!("recording-{}.wav", history::now_ms()));
    match media::write_wav(&path, samples) {
        Ok(()) => Some(path),
        Err(e) => {
            eprintln!("[history] couldn't save recording: {e}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_show_their_detail_when_they_have_one() {
        assert_eq!(Error::NoModel.to_string(), "No model selected");
        assert_eq!(Error::NoSpeech.to_string(), "No speech detected");
        assert_eq!(
            Error::ModelLoad("file is corrupt".into()).to_string(),
            "Model load failed: file is corrupt"
        );
        assert_eq!(
            Error::Transcribe("out of memory".into()).to_string(),
            "Transcription failed: out of memory"
        );
    }

    #[test]
    fn short_messages_leave_out_the_detail() {
        let error = Error::Transcribe("out of memory".into());
        assert_eq!(error.message(), "Transcription failed");
        assert_eq!(error.detail(), Some("out of memory"));
        assert_eq!(Error::NoSpeech.detail(), None);
    }

    #[test]
    fn worker_failures_keep_their_error_category() {
        assert!(matches!(
            worker_error(worker::WorkerFailure {
                kind: "model_load",
                message: "bad weights".into(),
            }),
            Error::ModelLoad(_)
        ));
        assert!(matches!(
            worker_error(worker::WorkerFailure {
                kind: "cancelled",
                message: "cancelled".into(),
            }),
            Error::Transcribe(_)
        ));
    }

    #[test]
    fn worker_audio_is_a_real_temporary_wav() {
        let audio = WorkerAudio::new(&[0.0; 160]).unwrap();
        assert!(audio.path.is_file());
        let (samples, _) = media::decode_file(&audio.path).unwrap();
        assert_eq!(samples.len(), 160);
        let path = audio.path.clone();
        drop(audio);
        assert!(!path.exists());
    }
}
