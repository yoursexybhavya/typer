//! Short-lived speech workers used by on-demand memory mode.
//!
//! The GUI process only starts a worker and exchanges a small JSON response
//! with it. The worker owns the speech engine, so Metal, ONNX, CoreML and the
//! native model arenas belong to a process which exits as soon as transcription
//! ends.

use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdout, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};

use crate::{
    LockExt,
    engine::Engine,
    media, models,
    models::{ModelInfo, ModelStore},
};

/// A wedged native engine must not leave a worker (or its model arenas) behind.
const WORKER_TIMEOUT: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WorkerFailure {
    pub kind: &'static str,
    pub message: String,
}

impl WorkerFailure {
    fn new(kind: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for WorkerFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.kind, self.message)
    }
}

impl std::error::Error for WorkerFailure {}

#[derive(Default)]
pub(crate) struct WorkerManager {
    state: Mutex<WorkerState>,
}

#[derive(Default)]
struct WorkerState {
    active: Option<Arc<WorkerProcess>>,
}

struct WorkerProcess {
    child: Mutex<Child>,
    model_id: &'static str,
    prewarmed: bool,
    cancelled: AtomicBool,
    running: AtomicBool,
}

impl Drop for WorkerManager {
    fn drop(&mut self) {
        let state = self
            .state
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(process) = state.active.take() {
            kill_process(&process);
        }
    }
}

impl WorkerManager {
    /// Starts a worker while the user is recording. It loads the model and
    /// waits for the audio request, so the first dictation does not pay the
    /// native model initialization cost after the hotkey is released.
    pub fn prewarm(&self, model: &'static ModelInfo, models_dir: &Path, language: &str) {
        let previous = {
            let mut state = self.state.lock_unpoisoned();
            if let Some(active) = state.active.as_ref() {
                // Never replace a worker which is already doing useful work.
                if active.model_id == model.id
                    || active.running.load(Ordering::Acquire)
                    || active.cancelled.load(Ordering::Acquire)
                {
                    return;
                }
            }
            let process = match spawn_worker(model, models_dir, language, None, true) {
                Ok(process) => process,
                Err(error) => {
                    eprintln!("[worker] pre-warm could not start: {error}");
                    return;
                }
            };
            state.active.replace(process)
        };
        if let Some(previous) = previous {
            kill_process(&previous);
        }
    }

    /// Kills only a pre-warm worker. An active transcription is left alone so
    /// changing an unrelated setting cannot silently discard a transcript.
    pub fn cancel_prewarm(&self) {
        let process =
            {
                let mut state = self.state.lock_unpoisoned();
                if state.active.as_ref().is_some_and(|active| {
                    active.prewarmed && !active.running.load(Ordering::Acquire)
                }) {
                    state.active.take()
                } else {
                    None
                }
            };
        if let Some(process) = process {
            kill_process(&process);
        }
    }

    /// Kills the current worker, including one performing transcription.
    pub fn cancel_active(&self) {
        let process = self.state.lock_unpoisoned().active.take();
        if let Some(process) = process {
            kill_process(&process);
        }
    }

    pub fn active_model(&self) -> Option<&'static str> {
        self.state
            .lock_unpoisoned()
            .active
            .as_ref()
            .map(|active| active.model_id)
    }

    /// Runs one request on a compatible pre-warmed worker, or starts a fresh
    /// one-shot worker with the temporary WAV path in its CLI arguments.
    pub fn transcribe(
        &self,
        model: &'static ModelInfo,
        models_dir: &Path,
        audio_path: &Path,
        language: &str,
    ) -> Result<String, WorkerFailure> {
        let process = {
            let mut state = self.state.lock_unpoisoned();
            if state
                .active
                .as_ref()
                .is_some_and(|active| active.running.load(Ordering::Acquire))
            {
                return Err(WorkerFailure::new(
                    "transcribe",
                    "Another transcription is already running",
                ));
            }
            let existing = state.active.clone().filter(|active| {
                active.prewarmed
                    && active.model_id == model.id
                    && !active.cancelled.load(Ordering::Acquire)
            });
            match existing {
                Some(process) => process,
                None => {
                    if let Some(previous) = state.active.take() {
                        kill_process(&previous);
                    }
                    let process =
                        spawn_worker(model, models_dir, language, Some(audio_path), false)?;
                    state.active = Some(process.clone());
                    process
                }
            }
        };

        process.running.store(true, Ordering::Release);
        let result = if process.prewarmed {
            process.run_prewarmed(audio_path, language)
        } else {
            process.run_direct()
        };
        process.running.store(false, Ordering::Release);
        // This also reaps a child which returned malformed output or was killed
        // by cancellation. It is harmless after a normal worker exit.
        kill_process(&process);
        self.clear(&process);
        result
    }

    fn clear(&self, process: &Arc<WorkerProcess>) {
        let mut state = self.state.lock_unpoisoned();
        if state
            .active
            .as_ref()
            .is_some_and(|active| Arc::ptr_eq(active, process))
        {
            state.active = None;
        }
    }
}

fn spawn_worker(
    model: &'static ModelInfo,
    models_dir: &Path,
    language: &str,
    audio_path: Option<&Path>,
    prewarm: bool,
) -> Result<Arc<WorkerProcess>, WorkerFailure> {
    let executable = std::env::current_exe()
        .map_err(|error| WorkerFailure::new("input", format!("Couldn't locate Typer: {error}")))?;
    let mut command = Command::new(executable);
    command
        .arg("--transcribe-worker")
        .arg("--model")
        .arg(model.id)
        .arg("--models-dir")
        .arg(models_dir)
        .arg("--language")
        .arg(language);
    if prewarm {
        if audio_path.is_some() {
            return Err(WorkerFailure::new(
                "input",
                "A pre-warm worker cannot also receive --audio",
            ));
        }
        command.arg("--prewarm").stdin(Stdio::piped());
    } else {
        let audio_path = audio_path
            .ok_or_else(|| WorkerFailure::new("input", "A one-shot worker requires --audio"))?;
        command.arg("--audio").arg(audio_path).stdin(Stdio::null());
    }
    command
        .stdout(Stdio::piped())
        // Native engine logs must never corrupt the JSON stdout protocol.
        .stderr(Stdio::inherit());
    let child = command.spawn().map_err(|error| {
        WorkerFailure::new(
            "input",
            format!("Couldn't start the transcription worker: {error}"),
        )
    })?;
    Ok(Arc::new(WorkerProcess {
        child: Mutex::new(child),
        model_id: model.id,
        prewarmed: prewarm,
        cancelled: AtomicBool::new(false),
        running: AtomicBool::new(false),
    }))
}

impl WorkerProcess {
    fn run_direct(&self) -> Result<String, WorkerFailure> {
        if self.cancelled.load(Ordering::Acquire) {
            return Err(WorkerFailure::new("cancelled", "Transcription cancelled"));
        }
        let stdout = self.child.lock_unpoisoned().stdout.take().ok_or_else(|| {
            WorkerFailure::new("input", "The transcription worker has no output channel")
        })?;
        let output = self.read_output(stdout)?;
        let status = self.child.lock_unpoisoned().wait().map_err(|error| {
            WorkerFailure::new("transcribe", format!("Couldn't reap worker: {error}"))
        })?;
        parse_response(
            &output,
            status.success(),
            self.cancelled.load(Ordering::Acquire),
        )
    }

    fn run_prewarmed(&self, audio_path: &Path, language: &str) -> Result<String, WorkerFailure> {
        if self.cancelled.load(Ordering::Acquire) {
            return Err(WorkerFailure::new("cancelled", "Transcription cancelled"));
        }

        let (mut stdin, stdout) = {
            let mut child = self.child.lock_unpoisoned();
            let stdin = child.stdin.take().ok_or_else(|| {
                WorkerFailure::new("input", "The transcription worker has no input channel")
            })?;
            let stdout = child.stdout.take().ok_or_else(|| {
                WorkerFailure::new("input", "The transcription worker has no output channel")
            })?;
            (stdin, stdout)
        };

        let request = WorkerRequest {
            audio: audio_path.to_string_lossy().into_owned(),
            language: language.to_string(),
        };
        let write_result = (|| -> Result<(), String> {
            let bytes = serde_json::to_vec(&request).map_err(|error| error.to_string())?;
            stdin.write_all(&bytes).map_err(|error| error.to_string())?;
            stdin.write_all(b"\n").map_err(|error| error.to_string())?;
            stdin.flush().map_err(|error| error.to_string())
        })();
        drop(stdin);

        // Read the response even when writing failed: if model loading failed,
        // the child has already written the useful JSON error to stdout.
        let output = self.read_output(stdout)?;
        let status = self.child.lock_unpoisoned().wait().map_err(|error| {
            WorkerFailure::new("transcribe", format!("Couldn't reap worker: {error}"))
        })?;
        let parsed = parse_response(
            &output,
            status.success(),
            self.cancelled.load(Ordering::Acquire),
        );
        match (write_result, parsed) {
            (Err(write_error), Err(_)) if output.trim().is_empty() => {
                Err(WorkerFailure::new("input", write_error))
            }
            (_, result) => result,
        }
    }

    /// Reads stdout on another thread so cancellation can kill the child and
    /// wake this wait instead of leaving the GUI thread blocked in read_to_end.
    fn read_output(&self, mut stdout: ChildStdout) -> Result<String, WorkerFailure> {
        let (tx, rx) = mpsc::channel();
        let reader = thread::Builder::new()
            .name("speech-worker-output".into())
            .spawn(move || {
                let mut output = String::new();
                let result = stdout
                    .read_to_string(&mut output)
                    .map(|_| output)
                    .map_err(|error| error.to_string());
                let _ = tx.send(result);
            });
        let reader = match reader {
            Ok(reader) => reader,
            Err(error) => {
                kill_process_arc(self);
                return Err(WorkerFailure::new(
                    "input",
                    format!("Couldn't read worker output: {error}"),
                ));
            }
        };

        let output = match rx.recv_timeout(WORKER_TIMEOUT) {
            Ok(Ok(output)) => output,
            Ok(Err(error)) => {
                kill_process_arc(self);
                let _ = reader.join();
                return Err(WorkerFailure::new("input", error));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                kill_process_arc(self);
                let _ = reader.join();
                return Err(WorkerFailure::new(
                    "transcribe",
                    "The transcription worker timed out",
                ));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                kill_process_arc(self);
                let _ = reader.join();
                return Err(WorkerFailure::new(
                    "transcribe",
                    "The transcription worker stopped without a response",
                ));
            }
        };
        let _ = reader.join();
        Ok(output)
    }
}

// `kill_process_arc` is intentionally small: the process is behind an Arc so a
// cancellation thread can kill it while the transcription thread reads stdout.
fn kill_process_arc(process: &WorkerProcess) {
    process.cancelled.store(true, Ordering::Release);
    kill_process(process);
}

fn kill_process(process: &WorkerProcess) {
    process.cancelled.store(true, Ordering::Release);
    let mut child = process.child.lock_unpoisoned();
    let _ = child.kill();
    let _ = child.wait();
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkerRequest {
    audio: String,
    #[serde(default = "default_language")]
    language: String,
}

fn default_language() -> String {
    "auto".into()
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkerResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    transcript: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<String>,
}

impl WorkerResponse {
    fn transcript(transcript: String) -> Self {
        Self {
            transcript: Some(transcript),
            error: None,
            kind: None,
        }
    }

    fn error(kind: &'static str, message: String) -> Self {
        Self {
            transcript: None,
            error: Some(message),
            kind: Some(kind.into()),
        }
    }
}

fn parse_response(output: &str, success: bool, cancelled: bool) -> Result<String, WorkerFailure> {
    let line = output
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();
    if let Ok(response) = serde_json::from_str::<WorkerResponse>(line) {
        let WorkerResponse {
            transcript,
            error,
            kind,
        } = response;
        if let Some(error) = error {
            let kind = match kind.as_deref() {
                Some("model_load") => "model_load",
                Some("transcribe") => "transcribe",
                Some("cancelled") => "cancelled",
                _ => "input",
            };
            return Err(WorkerFailure::new(kind, error));
        }
        if let Some(transcript) = transcript {
            return Ok(transcript);
        }
    }
    if cancelled {
        return Err(WorkerFailure::new("cancelled", "Transcription cancelled"));
    }
    if !success {
        return Err(WorkerFailure::new(
            "transcribe",
            format!("The transcription worker exited without a response ({output})"),
        ));
    }
    Err(WorkerFailure::new(
        "transcribe",
        "The transcription worker returned invalid JSON",
    ))
}

#[derive(Default)]
struct WorkerOptions {
    model: Option<String>,
    models_dir: Option<PathBuf>,
    language: Option<String>,
    audio: Option<PathBuf>,
}

/// Entry point used by `main.rs` for the internal `--transcribe-worker` mode.
/// It deliberately does not build a Tauri application or register a tray icon.
pub fn worker_main(args: &[String]) -> i32 {
    let code = match run_worker_cli(args) {
        Ok(()) => 0,
        Err(failure) => {
            let response = WorkerResponse::error(failure.kind, failure.message);
            let json = serde_json::to_string(&response)
                .unwrap_or_else(|_| "{\"error\":\"Worker serialization failed\"}".into());
            println!("{json}");
            1
        }
    };
    let _ = std::io::stdout().flush();
    code
}

fn run_worker_cli(args: &[String]) -> Result<(), WorkerFailure> {
    let options = parse_options(args)?;
    let model_id = options
        .model
        .ok_or_else(|| WorkerFailure::new("input", "Missing --model"))?;
    let models_dir = options
        .models_dir
        .ok_or_else(|| WorkerFailure::new("input", "Missing --models-dir"))?;
    let model = models::find(&model_id)
        .ok_or_else(|| WorkerFailure::new("model_load", format!("Unknown model: {model_id}")))?;
    let store = ModelStore::new(models_dir);
    if !store.is_downloaded(model.id) {
        return Err(WorkerFailure::new(
            "model_load",
            format!("Model is not downloaded: {model_id}"),
        ));
    }

    crate::engine::silence_logs();
    let mut engine = Engine::load_standalone(model, &store.path(model))
        .map_err(|error| WorkerFailure::new("model_load", error))?;

    // Loading happens before reading stdin. That is what makes --prewarm
    // useful: the process is resident with weights ready while the user speaks.
    // One-shot callers instead receive the temporary WAV path in --audio.
    let (audio_path, language) = match options.audio {
        Some(path) => (path, options.language.unwrap_or_else(default_language)),
        None => read_request()?,
    };
    let (samples, _) =
        media::decode_file(&audio_path).map_err(|error| WorkerFailure::new("input", error))?;
    let transcript = engine
        .transcribe(&samples, &language)
        .map_err(|error| WorkerFailure::new("transcribe", error))?;
    let response = WorkerResponse::transcript(transcript);
    let json = serde_json::to_string(&response)
        .map_err(|error| WorkerFailure::new("input", error.to_string()))?;
    println!("{json}");
    Ok(())
}

fn parse_options(args: &[String]) -> Result<WorkerOptions, WorkerFailure> {
    let mut options = WorkerOptions::default();
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].clone();
        match arg.as_str() {
            "--model" => options.model = Some(option_value(args, &mut index, "--model")?),
            "--models-dir" => {
                options.models_dir = Some(PathBuf::from(option_value(
                    args,
                    &mut index,
                    "--models-dir",
                )?));
            }
            "--language" => {
                options.language = Some(option_value(args, &mut index, "--language")?);
            }
            "--audio" => {
                options.audio = Some(PathBuf::from(option_value(args, &mut index, "--audio")?));
            }
            "--prewarm" => {}
            other => {
                return Err(WorkerFailure::new(
                    "input",
                    format!("Unknown worker argument: {other}"),
                ));
            }
        }
        index += 1;
    }
    Ok(options)
}

fn option_value(args: &[String], index: &mut usize, name: &str) -> Result<String, WorkerFailure> {
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| WorkerFailure::new("input", format!("Missing value for {name}")))
}

fn read_request() -> Result<(PathBuf, String), WorkerFailure> {
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|error| WorkerFailure::new("input", format!("Couldn't read request: {error}")))?;
    if line.trim().is_empty() {
        return Err(WorkerFailure::new("input", "Worker request was empty"));
    }
    let request: WorkerRequest = serde_json::from_str(&line)
        .map_err(|error| WorkerFailure::new("input", format!("Invalid worker request: {error}")))?;
    Ok((PathBuf::from(request.audio), request.language))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_response_round_trips_transcript_and_error() {
        let transcript = WorkerResponse::transcript("hello world".into());
        let json = serde_json::to_string(&transcript).unwrap();
        let decoded: WorkerResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.transcript.as_deref(), Some("hello world"));

        let error = WorkerResponse::error("model_load", "bad weights".into());
        let json = serde_json::to_string(&error).unwrap();
        let decoded: WorkerResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.error.as_deref(), Some("bad weights"));
        assert_eq!(decoded.kind.as_deref(), Some("model_load"));
    }

    #[test]
    fn worker_options_accept_the_internal_protocol() {
        let args = [
            "--model".into(),
            "base".into(),
            "--models-dir".into(),
            "/tmp/models".into(),
            "--language".into(),
            "en".into(),
            "--audio".into(),
            "/tmp/recording.wav".into(),
        ];
        let options = parse_options(&args).unwrap();
        assert_eq!(options.model.as_deref(), Some("base"));
        assert_eq!(options.models_dir, Some(PathBuf::from("/tmp/models")));
        assert_eq!(options.language.as_deref(), Some("en"));
        assert_eq!(options.audio, Some(PathBuf::from("/tmp/recording.wav")));
    }

    #[test]
    fn invalid_worker_json_is_an_error_not_a_transcript() {
        let error = parse_response("not json", false, false).unwrap_err();
        assert_eq!(error.kind, "transcribe");
        assert!(parse_response("", true, true).is_err());
    }

    #[test]
    fn json_errors_take_precedence_over_process_status() {
        let error = parse_response(
            "{\"error\":\"bad weights\",\"kind\":\"model_load\"}",
            false,
            false,
        )
        .unwrap_err();
        assert_eq!(error.kind, "model_load");
        assert_eq!(error.message, "bad weights");
    }
}
