//! Speech model catalog and downloads.
//!
//! - Whisper: GGML files that whisper.cpp publishes on Hugging Face. On macOS
//!   each also gets a CoreML encoder so it can run on the Neural Engine.
//! - Parakeet: int8 ONNX exports of NVIDIA's Parakeet TDT, one folder of files.
//! - TinyASR: Telegram's quantized INT4 Zipformer/Zapformer language packs +
//!   shared Silero VAD, TinyLID, and TinyPar companion files.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use futures_util::StreamExt;
use serde::Serialize;
use tokio::io::AsyncWriteExt;

use crate::{LockExt, platform};

const WHISPER_BASE_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";
const TINYASR_BASE_URL: &str =
    "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models";

/// Shared companion files for TinyASR models, stored in `models/tinyasr/`.
const TINYASR_SHARED_FILES: &[&str] = &["silero_vad.onnx", "tinylid.bin", "tinypar.tpar"];

/// Files in a Parakeet model folder, as `ParakeetModel::load` expects them.
const PARAKEET_FILES: &[&str] = &[
    "nemo128.onnx",
    "vocab.txt",
    "decoder_joint-model.int8.onnx",
    "encoder-model.int8.onnx",
];

/// Languages Parakeet TDT v3 transcribes.
const PARAKEET_V3_LANGUAGES: &[&str] = &[
    "bg", "cs", "da", "de", "el", "en", "es", "et", "fi", "fr", "hr", "hu", "it", "lt", "lv", "mt",
    "nl", "pl", "pt", "ro", "ru", "sk", "sl", "sv", "uk",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EngineKind {
    Whisper,
    Parakeet,
    TinyAsr,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub engine: EngineKind,
    /// Whisper: the GGML file name. Parakeet: the folder name. TinyASR: `tinyasr/<pack>.tzf`.
    #[serde(skip)]
    pub file: &'static str,
    /// Hugging Face repo for Parakeet files.
    #[serde(skip)]
    pub repo: &'static str,
    /// CoreML encoder for the Neural Engine, as published next to the GGML file.
    #[serde(skip)]
    pub coreml_encoder: Option<&'static str>,
    /// Download size of the model itself, without the Neural Engine companion.
    pub size_mb: u32,
    /// Extra download for Neural Engine acceleration, where available.
    pub accelerator_mb: u32,
    pub english_only: bool,
    /// Languages the model can transcribe, or `None` for every Whisper language.
    pub languages: Option<&'static [&'static str]>,
    pub description: &'static str,
    /// Relative scores out of 10, shown as bars and plotted in the STT comparison graph.
    pub speed: f64,
    pub accuracy: f64,
    pub min_ram_gb: u32,
}

/// Neural Engine files up to this size download with the model. Larger ones
/// (1.1 GB for Turbo) are an optional extra the user adds from Speech Models.
const AUTO_ACCELERATOR_MB: u32 = 200;

impl ModelInfo {
    pub fn supports_language(&self, language: &str) -> bool {
        language == "auto"
            || self
                .languages
                .is_none_or(|languages| languages.contains(&language))
    }
}

const WHISPER: ModelInfo = ModelInfo {
    id: "",
    name: "",
    engine: EngineKind::Whisper,
    file: "",
    repo: "",
    coreml_encoder: None,
    size_mb: 0,
    accelerator_mb: 0,
    english_only: false,
    languages: None,
    description: "",
    speed: 0.0,
    accuracy: 0.0,
    min_ram_gb: 0,
};

const TINYASR: ModelInfo = ModelInfo {
    engine: EngineKind::TinyAsr,
    speed: 9.9,
    accuracy: 7.5,
    min_ram_gb: 1,
    ..WHISPER
};

pub const CATALOG: &[ModelInfo] = &[
    // ---- Parakeet (ONNX Runtime) ----
    ModelInfo {
        id: "parakeet-tdt-v3",
        name: "Parakeet v3",
        engine: EngineKind::Parakeet,
        file: "parakeet-tdt-0.6b-v3-int8",
        repo: "istupakov/parakeet-tdt-0.6b-v3-onnx",
        size_mb: 640,
        languages: Some(PARAKEET_V3_LANGUAGES),
        description: "Fastest flagship model, with punctuation. English and 24 European languages.",
        speed: 9.7,
        accuracy: 9.2,
        min_ram_gb: 4,
        ..WHISPER
    },
    ModelInfo {
        id: "parakeet-tdt-v2",
        name: "Parakeet v2 (English)",
        engine: EngineKind::Parakeet,
        file: "parakeet-tdt-0.6b-v2-int8",
        repo: "istupakov/parakeet-tdt-0.6b-v2-onnx",
        size_mb: 631,
        english_only: true,
        languages: Some(&["en"]),
        description: "Very fast and accurate for English dictation.",
        speed: 9.8,
        accuracy: 9.1,
        min_ram_gb: 4,
        ..WHISPER
    },
    // ---- Whisper (whisper.cpp GGML + CoreML) ----
    ModelInfo {
        id: "large-v3-turbo-q5",
        name: "Whisper Large v3 Turbo (Q5)",
        file: "ggml-large-v3-turbo-q5_0.bin",
        coreml_encoder: Some("ggml-large-v3-turbo-encoder.mlmodelc.zip"),
        size_mb: 547,
        accelerator_mb: 1119,
        description: "Near-flagship accuracy at a third of the size. Great for dictation in any language.",
        speed: 7.5,
        accuracy: 9.4,
        min_ram_gb: 6,
        ..WHISPER
    },
    ModelInfo {
        id: "large-v3-turbo-q8",
        name: "Whisper Large v3 Turbo (Q8)",
        file: "ggml-large-v3-turbo-q8_0.bin",
        coreml_encoder: Some("ggml-large-v3-turbo-encoder.mlmodelc.zip"),
        size_mb: 834,
        accelerator_mb: 1119,
        description: "8-bit quantized Large v3 Turbo. Almost lossless accuracy with half the disk footprint.",
        speed: 7.2,
        accuracy: 9.45,
        min_ram_gb: 6,
        ..WHISPER
    },
    ModelInfo {
        id: "large-v3-turbo",
        name: "Whisper Large v3 Turbo",
        file: "ggml-large-v3-turbo.bin",
        coreml_encoder: Some("ggml-large-v3-turbo-encoder.mlmodelc.zip"),
        size_mb: 1624,
        accelerator_mb: 1119,
        description: "The most accurate fast Whisper model. Best on machines with a fast GPU.",
        speed: 7.0,
        accuracy: 9.5,
        min_ram_gb: 8,
        ..WHISPER
    },
    ModelInfo {
        id: "large-v3-q5",
        name: "Whisper Large v3 (Q5)",
        file: "ggml-large-v3-q5_0.bin",
        coreml_encoder: Some("ggml-large-v3-encoder.mlmodelc.zip"),
        size_mb: 1031,
        accelerator_mb: 1121,
        description: "5-bit quantized full Large v3 model. Maximum multilingual precision.",
        speed: 5.5,
        accuracy: 9.6,
        min_ram_gb: 8,
        ..WHISPER
    },
    ModelInfo {
        id: "large-v3",
        name: "Whisper Large v3",
        file: "ggml-large-v3.bin",
        coreml_encoder: Some("ggml-large-v3-encoder.mlmodelc.zip"),
        size_mb: 2952,
        accelerator_mb: 1121,
        description: "Full unquantized Whisper v3 flagship. Highest accuracy across 99 languages.",
        speed: 5.0,
        accuracy: 9.7,
        min_ram_gb: 12,
        ..WHISPER
    },
    ModelInfo {
        id: "large-v2-q5",
        name: "Whisper Large v2 (Q5)",
        file: "ggml-large-v2-q5_0.bin",
        coreml_encoder: Some("ggml-large-v2-encoder.mlmodelc.zip"),
        size_mb: 1031,
        accelerator_mb: 1120,
        description: "5-bit quantized Large v2. Strong punctuation and low hallucination.",
        speed: 5.5,
        accuracy: 9.4,
        min_ram_gb: 8,
        ..WHISPER
    },
    ModelInfo {
        id: "large-v2",
        name: "Whisper Large v2",
        file: "ggml-large-v2.bin",
        coreml_encoder: Some("ggml-large-v2-encoder.mlmodelc.zip"),
        size_mb: 2952,
        accelerator_mb: 1120,
        description: "Full Whisper Large v2 checkpoint.",
        speed: 5.0,
        accuracy: 9.5,
        min_ram_gb: 12,
        ..WHISPER
    },
    ModelInfo {
        id: "medium-en-q5",
        name: "Whisper Medium (English Q5)",
        file: "ggml-medium.en-q5_0.bin",
        coreml_encoder: Some("ggml-medium.en-encoder.mlmodelc.zip"),
        size_mb: 514,
        accelerator_mb: 541,
        english_only: true,
        languages: Some(&["en"]),
        description: "Quantized Medium English model. Strong accuracy under 520 MB.",
        speed: 7.1,
        accuracy: 8.9,
        min_ram_gb: 6,
        ..WHISPER
    },
    ModelInfo {
        id: "medium-en",
        name: "Whisper Medium (English)",
        file: "ggml-medium.en.bin",
        coreml_encoder: Some("ggml-medium.en-encoder.mlmodelc.zip"),
        size_mb: 1463,
        accelerator_mb: 541,
        english_only: true,
        languages: Some(&["en"]),
        description: "Full Medium English model for high-accuracy English transcription.",
        speed: 6.4,
        accuracy: 9.0,
        min_ram_gb: 6,
        ..WHISPER
    },
    ModelInfo {
        id: "medium-q5",
        name: "Whisper Medium (Q5)",
        file: "ggml-medium-q5_0.bin",
        coreml_encoder: Some("ggml-medium-encoder.mlmodelc.zip"),
        size_mb: 514,
        accelerator_mb: 542,
        description: "Quantized multilingual Medium model. Good accuracy across 99 languages.",
        speed: 7.0,
        accuracy: 8.8,
        min_ram_gb: 6,
        ..WHISPER
    },
    ModelInfo {
        id: "medium",
        name: "Whisper Medium",
        file: "ggml-medium.bin",
        coreml_encoder: Some("ggml-medium-encoder.mlmodelc.zip"),
        size_mb: 1463,
        accelerator_mb: 542,
        description: "Full multilingual Medium model.",
        speed: 6.3,
        accuracy: 8.9,
        min_ram_gb: 6,
        ..WHISPER
    },
    ModelInfo {
        id: "small-en",
        name: "Whisper Small (English)",
        file: "ggml-small.en.bin",
        coreml_encoder: Some("ggml-small.en-encoder.mlmodelc.zip"),
        size_mb: 466,
        accelerator_mb: 155,
        english_only: true,
        languages: Some(&["en"]),
        description: "Good balance of speed and accuracy for English.",
        speed: 8.0,
        accuracy: 8.5,
        min_ram_gb: 4,
        ..WHISPER
    },
    ModelInfo {
        id: "small-en-q5",
        name: "Whisper Small (English Q5)",
        file: "ggml-small.en-q5_1.bin",
        coreml_encoder: Some("ggml-small.en-encoder.mlmodelc.zip"),
        size_mb: 181,
        accelerator_mb: 155,
        english_only: true,
        languages: Some(&["en"]),
        description: "Compact 5-bit quantized Small English model.",
        speed: 8.4,
        accuracy: 8.3,
        min_ram_gb: 3,
        ..WHISPER
    },
    ModelInfo {
        id: "small",
        name: "Whisper Small",
        file: "ggml-small.bin",
        coreml_encoder: Some("ggml-small-encoder.mlmodelc.zip"),
        size_mb: 465,
        accelerator_mb: 156,
        description: "Balanced multilingual model for everyday dictation.",
        speed: 7.9,
        accuracy: 8.3,
        min_ram_gb: 4,
        ..WHISPER
    },
    ModelInfo {
        id: "small-q5",
        name: "Whisper Small (Q5)",
        file: "ggml-small-q5_1.bin",
        coreml_encoder: Some("ggml-small-encoder.mlmodelc.zip"),
        size_mb: 181,
        accelerator_mb: 156,
        description: "Compact 5-bit quantized multilingual Small model.",
        speed: 8.3,
        accuracy: 8.1,
        min_ram_gb: 3,
        ..WHISPER
    },
    ModelInfo {
        id: "base-en",
        name: "Whisper Base (English)",
        file: "ggml-base.en.bin",
        coreml_encoder: Some("ggml-base.en-encoder.mlmodelc.zip"),
        size_mb: 142,
        accelerator_mb: 36,
        english_only: true,
        languages: Some(&["en"]),
        description: "Fast on any machine. Fine for short English dictation.",
        speed: 9.0,
        accuracy: 7.5,
        min_ram_gb: 2,
        ..WHISPER
    },
    ModelInfo {
        id: "base-en-q5",
        name: "Whisper Base (English Q5)",
        file: "ggml-base.en-q5_1.bin",
        coreml_encoder: Some("ggml-base.en-encoder.mlmodelc.zip"),
        size_mb: 57,
        accelerator_mb: 36,
        english_only: true,
        languages: Some(&["en"]),
        description: "Quantized Base English model (~57 MB).",
        speed: 9.2,
        accuracy: 7.3,
        min_ram_gb: 2,
        ..WHISPER
    },
    ModelInfo {
        id: "base",
        name: "Whisper Base",
        file: "ggml-base.bin",
        coreml_encoder: Some("ggml-base-encoder.mlmodelc.zip"),
        size_mb: 142,
        accelerator_mb: 36,
        description: "Small and quick to download. A good way to get started in any language.",
        speed: 9.0,
        accuracy: 7.3,
        min_ram_gb: 2,
        ..WHISPER
    },
    ModelInfo {
        id: "base-q5",
        name: "Whisper Base (Q5)",
        file: "ggml-base-q5_1.bin",
        coreml_encoder: Some("ggml-base-encoder.mlmodelc.zip"),
        size_mb: 57,
        accelerator_mb: 36,
        description: "Quantized multilingual Base model (~57 MB).",
        speed: 9.2,
        accuracy: 7.1,
        min_ram_gb: 2,
        ..WHISPER
    },
    ModelInfo {
        id: "tiny-en",
        name: "Whisper Tiny (English)",
        file: "ggml-tiny.en.bin",
        coreml_encoder: Some("ggml-tiny.en-encoder.mlmodelc.zip"),
        size_mb: 75,
        accelerator_mb: 14,
        english_only: true,
        languages: Some(&["en"]),
        description: "Ultra-fast English Whisper model for older CPUs.",
        speed: 9.6,
        accuracy: 6.3,
        min_ram_gb: 2,
        ..WHISPER
    },
    ModelInfo {
        id: "tiny-en-q5",
        name: "Whisper Tiny (English Q5)",
        file: "ggml-tiny.en-q5_1.bin",
        coreml_encoder: Some("ggml-tiny.en-encoder.mlmodelc.zip"),
        size_mb: 31,
        accelerator_mb: 14,
        english_only: true,
        languages: Some(&["en"]),
        description: "Smallest quantized English Whisper model (~31 MB).",
        speed: 9.7,
        accuracy: 6.1,
        min_ram_gb: 1,
        ..WHISPER
    },
    ModelInfo {
        id: "tiny",
        name: "Whisper Tiny",
        file: "ggml-tiny.bin",
        coreml_encoder: Some("ggml-tiny-encoder.mlmodelc.zip"),
        size_mb: 75,
        accelerator_mb: 14,
        description: "Fastest Whisper model and least accurate. Useful for testing.",
        speed: 9.5,
        accuracy: 6.0,
        min_ram_gb: 2,
        ..WHISPER
    },
    ModelInfo {
        id: "tiny-q5",
        name: "Whisper Tiny (Q5)",
        file: "ggml-tiny-q5_1.bin",
        coreml_encoder: Some("ggml-tiny-encoder.mlmodelc.zip"),
        size_mb: 31,
        accelerator_mb: 14,
        description: "Smallest quantized multilingual Whisper model (~31 MB).",
        speed: 9.6,
        accuracy: 5.8,
        min_ram_gb: 1,
        ..WHISPER
    },
    // ---- TinyASR (Telegram INT4 Zipformer — all 38 language packs) ----
    ModelInfo {
        id: "tinyasr-en-es-it-pt",
        name: "TinyASR English / Romance",
        file: "tinyasr/en-es-it-pt.tzf",
        size_mb: 35,
        languages: Some(&["en", "es", "it", "pt"]),
        description: "Telegram TinyASR INT4 model (~35 MB). English, Spanish, Italian, Portuguese.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-hi-mr-ur",
        name: "TinyASR Hindi / Marathi / Urdu",
        file: "tinyasr/hi-mr-ur.tzf",
        size_mb: 41,
        languages: Some(&["hi", "mr", "ur"]),
        description: "Telegram TinyASR INT4 model (~41 MB). Hindi, Marathi, Urdu.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-en-ru-uk",
        name: "TinyASR English / Russian / Ukrainian",
        file: "tinyasr/en-ru-uk.tzf",
        size_mb: 33,
        languages: Some(&["en", "ru", "uk"]),
        description: "Telegram TinyASR INT4 model (~33 MB). English, Russian, Ukrainian.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-fr-de",
        name: "TinyASR French / German",
        file: "tinyasr/fr-de.tzf",
        size_mb: 32,
        languages: Some(&["fr", "de"]),
        description: "Telegram TinyASR INT4 model (~32 MB). French, German.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-zh",
        name: "TinyASR Chinese (Mandarin)",
        file: "tinyasr/zh.tzf",
        size_mb: 36,
        languages: Some(&["zh"]),
        description: "Telegram TinyASR INT4 model (~36 MB). Mandarin Chinese.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-ja",
        name: "TinyASR Japanese",
        file: "tinyasr/ja.tzf",
        size_mb: 37,
        languages: Some(&["ja"]),
        description: "Telegram TinyASR INT4 model (~37 MB). Japanese.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-ko",
        name: "TinyASR Korean",
        file: "tinyasr/ko.tzf",
        size_mb: 36,
        languages: Some(&["ko"]),
        description: "Telegram TinyASR INT4 model (~36 MB). Korean.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-yue",
        name: "TinyASR Cantonese",
        file: "tinyasr/yue.tzf",
        size_mb: 38,
        languages: Some(&["yue"]),
        description: "Telegram TinyASR INT4 model (~38 MB). Cantonese.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-ar",
        name: "TinyASR Arabic",
        file: "tinyasr/ar.tzf",
        size_mb: 30,
        languages: Some(&["ar"]),
        description: "Telegram TinyASR INT4 model (~30 MB). Arabic.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-en-fa",
        name: "TinyASR English / Persian",
        file: "tinyasr/en-fa.tzf",
        size_mb: 29,
        languages: Some(&["en", "fa"]),
        description: "Telegram TinyASR INT4 model (~29 MB). English, Persian.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-fa",
        name: "TinyASR Persian",
        file: "tinyasr/fa.tzf",
        size_mb: 34,
        languages: Some(&["fa"]),
        description: "Telegram TinyASR INT4 model (~34 MB). Persian.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-he",
        name: "TinyASR Hebrew",
        file: "tinyasr/he.tzf",
        size_mb: 36,
        languages: Some(&["he"]),
        description: "Telegram TinyASR INT4 model (~36 MB). Hebrew.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-tr-az",
        name: "TinyASR Turkish / Azerbaijani",
        file: "tinyasr/tr-az.tzf",
        size_mb: 30,
        languages: Some(&["tr", "az"]),
        description: "Telegram TinyASR INT4 model (~30 MB). Turkish, Azerbaijani.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-id-ms",
        name: "TinyASR Indonesian / Malay",
        file: "tinyasr/id-ms.tzf",
        size_mb: 30,
        languages: Some(&["id", "ms"]),
        description: "Telegram TinyASR INT4 model (~30 MB). Indonesian, Malay.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-vi",
        name: "TinyASR Vietnamese",
        file: "tinyasr/vi.tzf",
        size_mb: 35,
        languages: Some(&["vi"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Vietnamese.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-th-lo",
        name: "TinyASR Thai / Lao",
        file: "tinyasr/th-lo.tzf",
        size_mb: 35,
        languages: Some(&["th", "lo"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Thai, Lao.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-nl-sv-no-da-is-af",
        name: "TinyASR Germanic / Nordic",
        file: "tinyasr/nl-sv-no-da-is-af.tzf",
        size_mb: 37,
        languages: Some(&["nl", "sv", "no", "da", "is", "af"]),
        description: "Telegram TinyASR INT4 model (~37 MB). Dutch, Swedish, Norwegian, Danish, Icelandic, Afrikaans.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-pl-cs-sk",
        name: "TinyASR West Slavic",
        file: "tinyasr/pl-cs-sk.tzf",
        size_mb: 30,
        languages: Some(&["pl", "cs", "sk"]),
        description: "Telegram TinyASR INT4 model (~30 MB). Polish, Czech, Slovak.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-hu-fi-et",
        name: "TinyASR Finno-Ugric",
        file: "tinyasr/hu-fi-et.tzf",
        size_mb: 36,
        languages: Some(&["hu", "fi", "et"]),
        description: "Telegram TinyASR INT4 model (~36 MB). Hungarian, Finnish, Estonian.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-ro-sq",
        name: "TinyASR Romanian / Albanian",
        file: "tinyasr/ro-sq.tzf",
        size_mb: 35,
        languages: Some(&["ro", "sq"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Romanian, Albanian.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-el",
        name: "TinyASR Greek",
        file: "tinyasr/el.tzf",
        size_mb: 34,
        languages: Some(&["el"]),
        description: "Telegram TinyASR INT4 model (~34 MB). Greek.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-bg-sr-hr-bs-sl-mk",
        name: "TinyASR South Slavic",
        file: "tinyasr/bg-sr-hr-bs-sl-mk.tzf",
        size_mb: 35,
        languages: Some(&["bg", "sr", "hr", "bs", "sl", "mk"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Bulgarian, Serbian, Croatian, Bosnian, Slovenian, Macedonian.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-lt-lv",
        name: "TinyASR Baltic",
        file: "tinyasr/lt-lv.tzf",
        size_mb: 35,
        languages: Some(&["lt", "lv"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Lithuanian, Latvian.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-be",
        name: "TinyASR Belarusian",
        file: "tinyasr/be.tzf",
        size_mb: 35,
        languages: Some(&["be"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Belarusian.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-ta-te-kn-ml",
        name: "TinyASR Dravidian (South India)",
        file: "tinyasr/ta-te-kn-ml.tzf",
        size_mb: 37,
        languages: Some(&["ta", "te", "kn", "ml"]),
        description: "Telegram TinyASR INT4 model (~37 MB). Tamil, Telugu, Kannada, Malayalam.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-gu-bn-pa-si-or-as",
        name: "TinyASR Indic Multi-Language",
        file: "tinyasr/gu-bn-pa-si-or-as.tzf",
        size_mb: 37,
        languages: Some(&["gu", "bn", "pa", "si", "or", "as"]),
        description: "Telegram TinyASR INT4 model (~37 MB). Gujarati, Bengali, Punjabi, Sinhala, Odia, Assamese.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-bn",
        name: "TinyASR Bengali",
        file: "tinyasr/bn.tzf",
        size_mb: 34,
        languages: Some(&["bn"]),
        description: "Telegram TinyASR INT4 model (~34 MB). Bengali.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-am",
        name: "TinyASR Amharic",
        file: "tinyasr/am.tzf",
        size_mb: 35,
        languages: Some(&["am"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Amharic.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-en-km",
        name: "TinyASR English / Khmer",
        file: "tinyasr/en-km.tzf",
        size_mb: 29,
        languages: Some(&["en", "km"]),
        description: "Telegram TinyASR INT4 model (~29 MB). English, Khmer.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-ka-hy",
        name: "TinyASR Georgian / Armenian",
        file: "tinyasr/ka-hy.tzf",
        size_mb: 35,
        languages: Some(&["ka", "hy"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Georgian, Armenian.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-kk-ky",
        name: "TinyASR Kazakh / Kyrgyz",
        file: "tinyasr/kk-ky.tzf",
        size_mb: 36,
        languages: Some(&["kk", "ky"]),
        description: "Telegram TinyASR INT4 model (~36 MB). Kazakh, Kyrgyz.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-ku",
        name: "TinyASR Kurdish",
        file: "tinyasr/ku.tzf",
        size_mb: 35,
        languages: Some(&["ku"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Kurdish.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-mn",
        name: "TinyASR Mongolian",
        file: "tinyasr/mn.tzf",
        size_mb: 35,
        languages: Some(&["mn"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Mongolian.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-my",
        name: "TinyASR Burmese",
        file: "tinyasr/my.tzf",
        size_mb: 34,
        languages: Some(&["my"]),
        description: "Telegram TinyASR INT4 model (~34 MB). Burmese.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-tg",
        name: "TinyASR Tajik",
        file: "tinyasr/tg.tzf",
        size_mb: 35,
        languages: Some(&["tg"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Tajik.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-tk",
        name: "TinyASR Turkmen",
        file: "tinyasr/tk.tzf",
        size_mb: 35,
        languages: Some(&["tk"]),
        description: "Telegram TinyASR INT4 model (~35 MB). Turkmen.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-tt-ba",
        name: "TinyASR Tatar / Bashkir",
        file: "tinyasr/tt-ba.tzf",
        size_mb: 36,
        languages: Some(&["tt", "ba"]),
        description: "Telegram TinyASR INT4 model (~36 MB). Tatar, Bashkir.",
        ..TINYASR
    },
    ModelInfo {
        id: "tinyasr-uz",
        name: "TinyASR Uzbek",
        file: "tinyasr/uz.tzf",
        size_mb: 33,
        languages: Some(&["uz"]),
        description: "Telegram TinyASR INT4 model (~33 MB). Uzbek.",
        ..TINYASR
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TtsEngineKind {
    SystemLocal,
    Piper,
    Kokoro,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsModelInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub engine: TtsEngineKind,
    #[serde(skip)]
    pub repo: &'static str,
    #[serde(skip)]
    pub files: &'static [&'static str],
    pub size_mb: u32,
    pub language: &'static str,
    pub description: &'static str,
    pub speed: f64,
    pub quality: f64,
    pub min_ram_gb: u32,
    pub requires_gpu: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsModelStatus {
    #[serde(flatten)]
    pub info: TtsModelInfo,
    pub downloaded: bool,
    pub downloading: bool,
}

pub const TTS_CATALOG: &[TtsModelInfo] = &[
    TtsModelInfo {
        id: "tts-system-local",
        name: "On-Device System Voices",
        engine: TtsEngineKind::SystemLocal,
        repo: "",
        files: &[],
        size_mb: 0,
        language: "All OS Languages",
        description: "Built-in macOS Neural / Siri voices, Windows SAPI5, or Linux eSpeak-NG. Instant offline synthesis.",
        speed: 9.9,
        quality: 7.4,
        min_ram_gb: 1,
        requires_gpu: false,
    },
    TtsModelInfo {
        id: "piper-en-lessac-medium",
        name: "Piper English US — Lessac",
        engine: TtsEngineKind::Piper,
        repo: "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/en/en_US/lessac/medium",
        files: &["en_US-lessac-medium.onnx", "en_US-lessac-medium.onnx.json"],
        size_mb: 63,
        language: "en-US",
        description: "Clear neutral American English VITS voice weights (ONNX INT8).",
        speed: 9.6,
        quality: 8.1,
        min_ram_gb: 2,
        requires_gpu: false,
    },
    TtsModelInfo {
        id: "piper-en-amy-medium",
        name: "Piper English US — Amy",
        engine: TtsEngineKind::Piper,
        repo: "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/en/en_US/amy/medium",
        files: &["en_US-amy-medium.onnx", "en_US-amy-medium.onnx.json"],
        size_mb: 63,
        language: "en-US",
        description: "Natural conversational US English female voice weights.",
        speed: 9.6,
        quality: 8.0,
        min_ram_gb: 2,
        requires_gpu: false,
    },
    TtsModelInfo {
        id: "piper-en-ryan-high",
        name: "Piper English US — Ryan High",
        engine: TtsEngineKind::Piper,
        repo: "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/en/en_US/ryan/high",
        files: &["en_US-ryan-high.onnx", "en_US-ryan-high.onnx.json"],
        size_mb: 121,
        language: "en-US",
        description: "High-fidelity VITS studio voice weights with richer prosody.",
        speed: 8.9,
        quality: 8.5,
        min_ram_gb: 4,
        requires_gpu: false,
    },
    TtsModelInfo {
        id: "piper-en-gb-alan-medium",
        name: "Piper English UK — Alan",
        engine: TtsEngineKind::Piper,
        repo: "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/en/en_GB/alan/medium",
        files: &["en_GB-alan-medium.onnx", "en_GB-alan-medium.onnx.json"],
        size_mb: 63,
        language: "en-GB",
        description: "Crisp British English narrator voice weights.",
        speed: 9.5,
        quality: 8.0,
        min_ram_gb: 2,
        requires_gpu: false,
    },
    TtsModelInfo {
        id: "piper-hi-pratham-medium",
        name: "Piper Hindi — Pratham",
        engine: TtsEngineKind::Piper,
        repo: "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/hi/hi_IN/pratham/medium",
        files: &[
            "hi_IN-pratham-medium.onnx",
            "hi_IN-pratham-medium.onnx.json",
        ],
        size_mb: 63,
        language: "hi-IN",
        description: "Fast offline Hindi speech synthesis weights.",
        speed: 9.5,
        quality: 7.8,
        min_ram_gb: 2,
        requires_gpu: false,
    },
    TtsModelInfo {
        id: "piper-hi-priyamvada-medium",
        name: "Piper Hindi — Priyamvada",
        engine: TtsEngineKind::Piper,
        repo: "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/hi/hi_IN/priyamvada/medium",
        files: &[
            "hi_IN-priyamvada-medium.onnx",
            "hi_IN-priyamvada-medium.onnx.json",
        ],
        size_mb: 63,
        language: "hi-IN",
        description: "Natural Hindi female ONNX synthesis weights.",
        speed: 9.5,
        quality: 7.9,
        min_ram_gb: 2,
        requires_gpu: false,
    },
    TtsModelInfo {
        id: "piper-es-davefx-medium",
        name: "Piper Spanish — DaveFX",
        engine: TtsEngineKind::Piper,
        repo: "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/es/es_ES/davefx/medium",
        files: &["es_ES-davefx-medium.onnx", "es_ES-davefx-medium.onnx.json"],
        size_mb: 63,
        language: "es-ES",
        description: "Spanish VITS ONNX speech synthesis weights.",
        speed: 9.5,
        quality: 7.8,
        min_ram_gb: 2,
        requires_gpu: false,
    },
    TtsModelInfo {
        id: "piper-fr-siwis-medium",
        name: "Piper French — Siwis",
        engine: TtsEngineKind::Piper,
        repo: "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/fr/fr_FR/siwis/medium",
        files: &["fr_FR-siwis-medium.onnx", "fr_FR-siwis-medium.onnx.json"],
        size_mb: 63,
        language: "fr-FR",
        description: "French VITS ONNX speech synthesis weights.",
        speed: 9.5,
        quality: 7.9,
        min_ram_gb: 2,
        requires_gpu: false,
    },
    TtsModelInfo {
        id: "piper-de-thorsten-high",
        name: "Piper German — Thorsten High",
        engine: TtsEngineKind::Piper,
        repo: "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/de/de_DE/thorsten/high",
        files: &["de_DE-thorsten-high.onnx", "de_DE-thorsten-high.onnx.json"],
        size_mb: 114,
        language: "de-DE",
        description: "High-quality German studio VITS ONNX weights.",
        speed: 8.9,
        quality: 8.4,
        min_ram_gb: 4,
        requires_gpu: false,
    },
    TtsModelInfo {
        id: "kokoro-82m-q8",
        name: "Kokoro 82M v1.0 (INT8 ONNX)",
        engine: TtsEngineKind::Kokoro,
        repo: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main",
        files: &["onnx/model_quantized.onnx", "config.json"],
        size_mb: 88,
        language: "en-US",
        description: "82M quantized ONNX neural voice weights. Balanced footprint for 4 GB+ RAM.",
        speed: 9.1,
        quality: 8.8,
        min_ram_gb: 4,
        requires_gpu: false,
    },
    TtsModelInfo {
        id: "kokoro-82m-fp16",
        name: "Kokoro 82M v1.0 (FP16 ONNX)",
        engine: TtsEngineKind::Kokoro,
        repo: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main",
        files: &["onnx/model_fp16.onnx", "config.json"],
        size_mb: 164,
        language: "en-US",
        description: "Half-precision 82M neural synthesis weights. Needs 8 GB+ RAM and GPU.",
        speed: 8.4,
        quality: 9.1,
        min_ram_gb: 8,
        requires_gpu: true,
    },
    TtsModelInfo {
        id: "kokoro-82m-fp32",
        name: "Kokoro 82M v1.0 (FP32 ONNX)",
        engine: TtsEngineKind::Kokoro,
        repo: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main",
        files: &["onnx/model.onnx", "config.json"],
        size_mb: 326,
        language: "en-US",
        description: "Full unquantized 32-bit ONNX weights for 16 GB+ RAM & Metal/CUDA workstations.",
        speed: 7.4,
        quality: 9.3,
        min_ram_gb: 16,
        requires_gpu: true,
    },
];

pub fn find_tts(id: &str) -> Option<&'static TtsModelInfo> {
    TTS_CATALOG.iter().find(|m| m.id == id)
}

/// Whether this build includes Parakeet. Intel Macs don't (see build.rs).
pub const PARAKEET: bool = cfg!(parakeet);

impl ModelInfo {
    /// Whether this build can run the model.
    pub fn is_available(&self) -> bool {
        self.engine != EngineKind::Parakeet || PARAKEET
    }
}

/// The models this build can run, in catalog order.
pub fn available() -> impl Iterator<Item = &'static ModelInfo> {
    CATALOG.iter().filter(|m| m.is_available())
}

/// A model this build can run, by id.
pub fn find(id: &str) -> Option<&'static ModelInfo> {
    available().find(|m| m.id == id)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelStatus {
    #[serde(flatten)]
    pub info: ModelInfo,
    /// Ready to transcribe.
    pub downloaded: bool,
    pub downloading: bool,
    /// Whether Neural Engine acceleration applies on this computer, and is installed.
    pub accelerator: Accelerator,
    /// What a fresh download fetches on this computer, including any Neural Engine files.
    pub download_mb: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Accelerator {
    /// Not offered for this model on this OS.
    None,
    Missing,
    Installed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub id: String,
    pub downloaded: u64,
    pub total: u64,
}

/// One file to fetch for a model.
struct Asset {
    url: String,
    /// Where the finished file (or, for zips, the extracted folder) ends up.
    dest: PathBuf,
    /// Zipped folders are extracted next to `dest` and the zip is removed.
    zipped: bool,
    /// Gzipped single files are decompressed into `dest`.
    gzipped: bool,
}

/// Gives up on a connection that stops sending data, instead of showing the
/// download as in progress forever.
const READ_TIMEOUT: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// How often download progress is reported.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(200);

pub struct ModelStore {
    dir: PathBuf,
    /// Downloads in progress, by model id, with their cancel flags.
    active: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl ModelStore {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            active: Mutex::new(HashMap::new()),
        }
    }

    /// Where downloaded and imported models live on disk.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Nothing panics while holding this lock and the map is valid after every
    /// operation, so a poisoned lock is still safe to use.
    fn active(&self) -> MutexGuard<'_, HashMap<String, Arc<AtomicBool>>> {
        self.active.lock_unpoisoned()
    }

    /// The Whisper file, TinyASR `.tzf` file, or Parakeet folder the engine loads.
    pub fn path(&self, model: &ModelInfo) -> PathBuf {
        self.dir.join(model.file)
    }

    fn coreml_path(&self, model: &ModelInfo) -> Option<PathBuf> {
        let zip = model.coreml_encoder.filter(|_| platform::NEURAL_ENGINE)?;
        Some(self.dir.join(zip.trim_end_matches(".zip")))
    }

    /// Files for a model on this OS. The Neural Engine companion is included when
    /// `with_accelerator` is true.
    fn assets(&self, model: &ModelInfo, with_accelerator: bool) -> Vec<Asset> {
        match model.engine {
            EngineKind::Whisper => {
                let mut assets = vec![Asset {
                    url: format!("{WHISPER_BASE_URL}/{}", model.file),
                    dest: self.path(model),
                    zipped: false,
                    gzipped: false,
                }];
                if let (true, Some(zip), Some(dest)) = (
                    with_accelerator,
                    model.coreml_encoder,
                    self.coreml_path(model),
                ) {
                    assets.push(Asset {
                        url: format!("{WHISPER_BASE_URL}/{zip}"),
                        dest,
                        zipped: true,
                        gzipped: false,
                    });
                }
                assets
            }
            EngineKind::Parakeet => PARAKEET_FILES
                .iter()
                .map(|file| Asset {
                    url: format!("https://huggingface.co/{}/resolve/main/{file}", model.repo),
                    dest: self.path(model).join(file),
                    zipped: false,
                    gzipped: false,
                })
                .collect(),
            EngineKind::TinyAsr => {
                let pack_file = model.file.strip_prefix("tinyasr/").unwrap_or(model.file);
                let mut assets = vec![Asset {
                    url: format!("{TINYASR_BASE_URL}/{pack_file}.gz"),
                    dest: self.path(model),
                    zipped: false,
                    gzipped: true,
                }];
                for shared in TINYASR_SHARED_FILES {
                    assets.push(Asset {
                        url: format!("{TINYASR_BASE_URL}/{shared}.gz"),
                        dest: self.dir.join("tinyasr").join(shared),
                        zipped: false,
                        gzipped: true,
                    });
                }
                assets
            }
        }
    }

    /// Ready to transcribe. Files only appear under their final names once
    /// complete, so presence means the download finished.
    pub fn is_downloaded(&self, id: &str) -> bool {
        find(id).is_some_and(|m| self.is_ready(m))
    }

    fn is_ready(&self, model: &ModelInfo) -> bool {
        match model.engine {
            EngineKind::Whisper => self.path(model).is_file(),
            EngineKind::Parakeet => {
                let dir = self.path(model);
                PARAKEET_FILES.iter().all(|f| dir.join(f).is_file())
            }
            EngineKind::TinyAsr => {
                self.path(model).is_file() && self.dir.join("tinyasr/silero_vad.onnx").is_file()
            }
        }
    }

    fn accelerator(&self, model: &ModelInfo) -> Accelerator {
        match self.coreml_path(model) {
            None => Accelerator::None,
            Some(path) if path.is_dir() => Accelerator::Installed,
            Some(_) => Accelerator::Missing,
        }
    }

    pub fn statuses(&self) -> Vec<ModelStatus> {
        let active = self.active();
        available()
            .map(|m| ModelStatus {
                info: *m,
                downloaded: self.is_ready(m),
                downloading: active.contains_key(m.id),
                accelerator: self.accelerator(m),
                download_mb: m.size_mb
                    + if auto_accelerator(m) {
                        m.accelerator_mb
                    } else {
                        0
                    },
            })
            .collect()
    }

    pub fn tts_dir(&self, id: &str) -> PathBuf {
        self.dir.join("tts").join(id)
    }

    fn tts_assets(&self, model: &TtsModelInfo) -> Vec<Asset> {
        let base_dir = self.tts_dir(model.id);
        model
            .files
            .iter()
            .map(|rel| {
                let name = Path::new(rel).file_name().unwrap_or_default();
                Asset {
                    url: format!("{}/{rel}", model.repo),
                    dest: base_dir.join(name),
                    zipped: false,
                    gzipped: false,
                }
            })
            .collect()
    }

    pub fn is_tts_ready(&self, model: &TtsModelInfo) -> bool {
        if model.engine == TtsEngineKind::SystemLocal {
            return true;
        }
        let dir = self.tts_dir(model.id);
        model.files.iter().all(|rel| {
            let name = Path::new(rel).file_name().unwrap_or_default();
            dir.join(name).is_file()
        })
    }

    pub fn tts_statuses(&self) -> Vec<TtsModelStatus> {
        let active = self.active();
        TTS_CATALOG
            .iter()
            .map(|m| TtsModelStatus {
                info: *m,
                downloaded: self.is_tts_ready(m),
                downloading: active.contains_key(m.id),
            })
            .collect()
    }

    pub fn delete_tts(&self, id: &str) -> Result<(), String> {
        let model = find_tts(id).ok_or("Unknown TTS model")?;
        if model.engine == TtsEngineKind::SystemLocal {
            return Err("Built-in system voices cannot be deleted".into());
        }
        let dir = self.tts_dir(model.id);
        match std::fs::remove_dir_all(&dir) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }

    pub async fn download_tts(
        &self,
        id: &str,
        on_progress: impl Fn(DownloadProgress),
    ) -> Result<(), String> {
        let model = find_tts(id).ok_or("Unknown TTS model")?;
        if model.engine == TtsEngineKind::SystemLocal {
            return Ok(());
        }
        let assets = self.tts_assets(model);
        self.download_missing_assets(id, assets, on_progress).await
    }

    /// Asks a running download to stop. It ends with a "Download cancelled" error.
    pub fn cancel(&self, id: &str) {
        if let Some(flag) = self.active().get(id) {
            flag.store(true, Ordering::Relaxed);
        }
    }

    /// Copies a locally obtained Whisper file, TinyASR `.tzf` file, or Parakeet folder into `self.dir`.
    pub fn import_local(&self, id: &str, raw_path: &Path) -> Result<(), String> {
        let model = find(id).ok_or("Unknown model")?;
        if self.active().contains_key(id) {
            return Err("Wait for the active download to finish or cancel it first".into());
        }
        let cleaned = raw_path
            .to_str()
            .map(str::trim)
            .map(|s| s.trim_matches('"').trim_matches('\''))
            .map(PathBuf::from)
            .unwrap_or_else(|| raw_path.to_path_buf());
        if !cleaned.exists() {
            return Err(format!("Path does not exist: {}", cleaned.display()));
        }
        let dest = self.path(model);
        if same_existing_path(&cleaned, &dest) {
            return if self.is_ready(model) {
                Ok(())
            } else {
                Err("The model folder is missing required files".into())
            };
        }

        match model.engine {
            EngineKind::Whisper => import_single_file(&cleaned, &dest, model.id, "GGML .bin"),
            EngineKind::TinyAsr => import_single_file(&cleaned, &dest, model.id, "TinyASR .tzf"),
            EngineKind::Parakeet => import_parakeet_dir(&cleaned, &dest, model.id),
        }
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        let model = find(id).ok_or("Unknown model")?;
        let mut paths = vec![self.path(model)];
        // Large Turbo and its compressed build share one encoder; keep it while either is installed.
        if let Some(coreml) = self.coreml_path(model) {
            let shared = CATALOG.iter().any(|other| {
                other.id != model.id
                    && other.coreml_encoder == model.coreml_encoder
                    && self.is_ready(other)
            });
            if !shared {
                paths.push(coreml);
            }
        }
        if model.engine == EngineKind::TinyAsr {
            let shared_other = CATALOG.iter().any(|other| {
                other.id != model.id && other.engine == EngineKind::TinyAsr && self.is_ready(other)
            });
            if !shared_other {
                for shared in TINYASR_SHARED_FILES {
                    paths.push(self.dir.join("tinyasr").join(shared));
                }
            }
        }
        for path in paths {
            let result = if path.is_dir() {
                std::fs::remove_dir_all(&path)
            } else {
                std::fs::remove_file(&path)
            };
            if let Err(e) = result
                && e.kind() != std::io::ErrorKind::NotFound
            {
                return Err(e.to_string());
            }
        }
        Ok(())
    }

    /// Downloads whatever the model is still missing, reporting combined progress
    /// a few times a second. `accelerator` asks for the Neural Engine files; by
    /// default they're included only when small. Also adds them to an
    /// already-installed Whisper model.
    pub async fn download(
        &self,
        id: &str,
        accelerator: Option<bool>,
        on_progress: impl Fn(DownloadProgress),
    ) -> Result<(), String> {
        let model = find(id).ok_or("Unknown model")?;
        let with_accelerator = accelerator.unwrap_or_else(|| auto_accelerator(model));
        let assets = self.assets(model, with_accelerator);
        self.download_missing_assets(id, assets, on_progress).await
    }

    async fn download_missing_assets(
        &self,
        id: &str,
        assets: Vec<Asset>,
        on_progress: impl Fn(DownloadProgress),
    ) -> Result<(), String> {
        let cancelled = Arc::new(AtomicBool::new(false));
        {
            let mut active = self.active();
            if active.contains_key(id) {
                return Err("This model is already downloading".into());
            }
            active.insert(id.to_string(), cancelled.clone());
        }
        // Clears the entry however this ends, including if the future is dropped.
        let _active = ActiveDownload { store: self, id };

        let missing: Vec<Asset> = assets
            .into_iter()
            .filter(|asset| !asset.dest.exists())
            .collect();
        if missing.is_empty() {
            return Ok(());
        }

        let client = reqwest::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .read_timeout(READ_TIMEOUT)
            .build()
            .map_err(|e| format!("Download failed: {e}"))?;
        let mut sizes = Vec::with_capacity(missing.len());
        for asset in &missing {
            let size = client
                .head(&asset.url)
                .send()
                .await
                .and_then(|r| r.error_for_status())
                .map_err(|e| format!("Download failed: {e}"))?
                .content_length()
                .unwrap_or(0);
            sizes.push(size);
        }
        let total: u64 = sizes.iter().sum();

        let mut done = 0;
        let report = |downloaded: u64| {
            on_progress(DownloadProgress {
                id: id.into(),
                downloaded,
                total,
            })
        };
        let download = Download {
            client: &client,
            model_id: id,
            cancelled: &cancelled,
        };
        for (asset, size) in missing.iter().zip(sizes) {
            download
                .fetch(asset, size, &|bytes| report(done + bytes))
                .await?;
            done += size;
        }
        report(total);
        Ok(())
    }
}

/// Removes a model from `ModelStore::active` when dropped.
struct ActiveDownload<'a> {
    store: &'a ModelStore,
    id: &'a str,
}

impl Drop for ActiveDownload<'_> {
    fn drop(&mut self) {
        self.store.active().remove(self.id);
    }
}

/// What every asset of one model's download shares.
struct Download<'a> {
    client: &'a reqwest::Client,
    /// Names the temporary files, so models sharing an asset (the Turbo encoder)
    /// can download at the same time without writing to the same file.
    model_id: &'a str,
    cancelled: &'a AtomicBool,
}

impl Download<'_> {
    async fn fetch(
        &self,
        asset: &Asset,
        expected: u64,
        on_bytes: &impl Fn(u64),
    ) -> Result<(), String> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Download cancelled".into());
        }
        let dir = asset.dest.parent().ok_or("Invalid model path")?;
        tokio::fs::create_dir_all(dir)
            .await
            .map_err(|e| e.to_string())?;
        let part = with_suffix(
            &asset.dest,
            &format!(
                ".{}{}",
                self.model_id,
                if asset.zipped {
                    ".zip.part"
                } else if asset.gzipped {
                    ".gz.part"
                } else {
                    ".part"
                }
            ),
        );

        if let Err(e) = self.fetch_to(&asset.url, &part, expected, on_bytes).await {
            let _ = tokio::fs::remove_file(&part).await;
            return Err(e);
        }

        let result = if asset.zipped {
            // Extract into a temporary folder, then move the result into place, so a
            // half-extracted folder never looks installed. Unzipping takes a while,
            // so it runs off the async runtime.
            let staging = with_suffix(&asset.dest, &format!(".{}.extracting", self.model_id));
            let (zip, dest) = (part.clone(), asset.dest.clone());
            let installed = tauri::async_runtime::spawn_blocking(move || {
                let result = install_zip(&zip, &staging, &dest);
                let _ = std::fs::remove_dir_all(&staging);
                result
            })
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
            installed.map_err(|e| format!("Couldn't unpack the Neural Engine files: {e}"))
        } else if asset.gzipped {
            let staging = with_suffix(&asset.dest, &format!(".{}.gunzip", self.model_id));
            let (gz, dest) = (part.clone(), asset.dest.clone());
            let installed = tauri::async_runtime::spawn_blocking(move || {
                let result = install_gzip(&gz, &staging, &dest);
                let _ = std::fs::remove_file(&staging);
                result
            })
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
            installed.map_err(|e| format!("Couldn't unpack model file: {e}"))
        } else {
            tokio::fs::rename(&part, &asset.dest)
                .await
                .map_err(|e| e.to_string())
        };
        let _ = tokio::fs::remove_file(&part).await;
        result
    }

    /// Streams `url` into `part`, flushed to disk, checking for cancellation as
    /// chunks arrive.
    async fn fetch_to(
        &self,
        url: &str,
        part: &Path,
        expected: u64,
        on_bytes: &impl Fn(u64),
    ) -> Result<(), String> {
        let response = self
            .client
            .get(url)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| format!("Download failed: {e}"))?;
        let mut file = tokio::fs::File::create(part)
            .await
            .map_err(|e| e.to_string())?;
        let mut stream = response.bytes_stream();
        let mut downloaded = 0u64;
        let mut last_report = Instant::now();

        while let Some(chunk) = stream.next().await {
            if self.cancelled.load(Ordering::Relaxed) {
                return Err("Download cancelled".into());
            }
            let chunk = chunk.map_err(|e| format!("Download interrupted: {e}"))?;
            file.write_all(&chunk).await.map_err(|e| e.to_string())?;
            downloaded += chunk.len() as u64;
            if last_report.elapsed() >= PROGRESS_INTERVAL {
                on_bytes(downloaded);
                last_report = Instant::now();
            }
        }
        if expected > 0 && downloaded != expected {
            return Err(format!(
                "Download incomplete: got {downloaded} of {expected} bytes"
            ));
        }
        // Flushed to disk before it's renamed into place, so a power loss can't
        // leave a truncated model under its final name. `flush` reports any
        // failed buffered write, which `sync_all` alone would not.
        file.flush().await.map_err(|e| e.to_string())?;
        file.sync_all().await.map_err(|e| e.to_string())
    }
}

fn same_existing_path(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(left), Ok(right)) => left == right,
        _ => a == b,
    }
}

fn import_single_file(
    source: &Path,
    dest: &Path,
    model_id: &str,
    kind: &str,
) -> Result<(), String> {
    let meta = std::fs::metadata(source).map_err(|e| format!("Couldn't inspect model: {e}"))?;
    if !meta.is_file() {
        return Err(format!("Select a {kind} model file, not a folder"));
    }
    if meta.len() == 0 {
        return Err("Model file is empty".into());
    }
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let part = with_suffix(dest, &format!(".{model_id}.import.part"));
    let copied = copy_synced(source, &part).and_then(|()| std::fs::rename(&part, dest));
    if copied.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    copied.map_err(|e| format!("Couldn't import model: {e}"))
}

fn import_parakeet_dir(source: &Path, dest: &Path, model_id: &str) -> Result<(), String> {
    if !source.is_dir() {
        return Err("Select the Parakeet model folder containing its ONNX files".into());
    }
    for file in PARAKEET_FILES {
        let src_file = source.join(file);
        let ok = std::fs::metadata(&src_file)
            .map(|m| m.is_file() && m.len() > 0)
            .unwrap_or(false);
        if !ok {
            return Err(format!("Missing required file in model folder: {file}"));
        }
    }
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let staging = with_suffix(dest, &format!(".{model_id}.import"));
    let _ = std::fs::remove_dir_all(&staging);
    let result = (|| -> std::io::Result<()> {
        std::fs::create_dir_all(&staging)?;
        for file in PARAKEET_FILES {
            copy_synced(&source.join(file), &staging.join(file))?;
        }
        if dest.exists() {
            std::fs::remove_dir_all(dest)?;
        }
        std::fs::rename(&staging, dest)
    })();
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&staging);
    }
    result.map_err(|e| format!("Couldn't import model folder: {e}"))
}

fn copy_synced(src: &Path, dst: &Path) -> std::io::Result<()> {
    let mut input = std::fs::File::open(src)?;
    let mut output = std::fs::File::create(dst)?;
    std::io::copy(&mut input, &mut output)?;
    output.sync_all()
}

/// Unzips `zip` into `staging` and moves the folder named like `dest` into place.
fn install_zip(zip: &Path, staging: &Path, dest: &Path) -> Result<(), String> {
    let _ = std::fs::remove_dir_all(staging);
    platform::extract_zip(zip, staging)?;
    let name = dest.file_name().ok_or("Invalid model path")?;
    match std::fs::rename(staging.join(name), dest) {
        Ok(()) => Ok(()),
        // Another model sharing these files finished first.
        Err(_) if dest.is_dir() => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

/// Decompresses a `.gz` file into `staging` and renames it to `dest`.
fn install_gzip(gz: &Path, staging: &Path, dest: &Path) -> Result<(), String> {
    let input = std::fs::File::open(gz).map_err(|e| e.to_string())?;
    let mut decoder = flate2::read::GzDecoder::new(input);
    let mut output = std::fs::File::create(staging).map_err(|e| e.to_string())?;
    std::io::copy(&mut decoder, &mut output).map_err(|e| e.to_string())?;
    output.sync_all().map_err(|e| e.to_string())?;
    match std::fs::rename(staging, dest) {
        Ok(()) => Ok(()),
        Err(_) if dest.is_file() => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

/// Whether a model's Neural Engine files download with it by default on this OS.
fn auto_accelerator(model: &ModelInfo) -> bool {
    platform::NEURAL_ENGINE
        && model.coreml_encoder.is_some()
        && model.accelerator_mb <= AUTO_ACCELERATOR_MB
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_ids_are_unique() {
        let mut ids: Vec<_> = CATALOG.iter().map(|m| m.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), CATALOG.len());
        assert_eq!(
            CATALOG
                .iter()
                .filter(|m| m.engine == EngineKind::TinyAsr)
                .count(),
            38
        );
    }

    #[test]
    fn language_support() {
        let v3 = find("parakeet-tdt-v3").unwrap();
        assert!(v3.supports_language("auto"));
        assert!(v3.supports_language("de"));
        assert!(!v3.supports_language("hi"));
        assert!(find("large-v3-turbo").unwrap().supports_language("hi"));
        assert!(!find("small-en").unwrap().supports_language("fr"));
        assert!(find("tinyasr-hi-mr-ur").unwrap().supports_language("hi"));
        assert!(!find("tinyasr-hi-mr-ur").unwrap().supports_language("fr"));
    }

    #[test]
    fn parakeet_assets_live_in_one_folder() {
        let store = ModelStore::new(PathBuf::from("/models"));
        let assets = store.assets(find("parakeet-tdt-v2").unwrap(), true);
        assert_eq!(assets.len(), PARAKEET_FILES.len());
        assert!(
            assets
                .iter()
                .all(|a| a.dest.starts_with("/models/parakeet-tdt-0.6b-v2-int8"))
        );
        assert!(
            assets[0]
                .url
                .starts_with("https://huggingface.co/istupakov/parakeet-tdt-0.6b-v2-onnx/")
        );
    }

    #[test]
    fn tinyasr_assets_include_shared_companions() {
        let store = ModelStore::new(PathBuf::from("/models"));
        let assets = store.assets(find("tinyasr-en-es-it-pt").unwrap(), false);
        assert_eq!(assets.len(), 1 + TINYASR_SHARED_FILES.len());
        assert!(assets.iter().all(|a| a.gzipped && !a.zipped));
        assert_eq!(
            assets[0].dest,
            PathBuf::from("/models/tinyasr/en-es-it-pt.tzf")
        );
        assert_eq!(
            assets[0].url,
            format!("{TINYASR_BASE_URL}/en-es-it-pt.tzf.gz")
        );
    }

    /// A fresh models directory under the system temp dir, removed on drop.
    struct TempStore {
        store: ModelStore,
        root: PathBuf,
    }

    impl TempStore {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!("typer-test-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir_all(&root).unwrap();
            Self {
                store: ModelStore::new(root.clone()),
                root,
            }
        }

        fn touch(&self, model: &ModelInfo) {
            let path = self.store.path(model);
            match model.engine {
                EngineKind::Whisper => std::fs::write(path, b"ggml").unwrap(),
                EngineKind::Parakeet => {
                    std::fs::create_dir_all(&path).unwrap();
                    for file in PARAKEET_FILES {
                        std::fs::write(path.join(file), b"onnx").unwrap();
                    }
                }
                EngineKind::TinyAsr => {
                    let dir = path.parent().unwrap();
                    std::fs::create_dir_all(dir).unwrap();
                    std::fs::write(&path, b"tzf").unwrap();
                    for file in TINYASR_SHARED_FILES {
                        std::fs::write(dir.join(file), b"shared").unwrap();
                    }
                }
            }
        }
    }

    impl Drop for TempStore {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn whisper_assets_add_the_encoder_only_when_asked_and_supported() {
        let store = ModelStore::new(PathBuf::from("/models"));
        let model = find("base").unwrap();

        let plain = store.assets(model, false);
        assert_eq!(plain.len(), 1);
        assert_eq!(plain[0].dest, PathBuf::from("/models/ggml-base.bin"));
        assert_eq!(plain[0].url, format!("{WHISPER_BASE_URL}/ggml-base.bin"));
        assert!(!plain[0].zipped);

        let accelerated = store.assets(model, true);
        if platform::NEURAL_ENGINE {
            assert_eq!(accelerated.len(), 2);
            let encoder = &accelerated[1];
            assert!(encoder.zipped);
            assert_eq!(
                encoder.dest,
                PathBuf::from("/models/ggml-base-encoder.mlmodelc")
            );
            assert!(encoder.url.ends_with("/ggml-base-encoder.mlmodelc.zip"));
        } else {
            assert_eq!(accelerated.len(), 1);
        }
    }

    #[test]
    fn statuses_include_small_encoders_in_the_download_size() {
        let store = ModelStore::new(PathBuf::from("/nonexistent/models"));
        let statuses = store.statuses();
        assert_eq!(statuses.len(), available().count());
        let size = |id: &str| {
            statuses
                .iter()
                .find(|s| s.info.id == id)
                .unwrap()
                .download_mb
        };
        let small = if platform::NEURAL_ENGINE {
            142 + 36
        } else {
            142
        };
        assert_eq!(size("base"), small);
        // Turbo's 1.1 GB encoder is an optional extra.
        assert_eq!(size("large-v3-turbo"), 1624);
        assert!(statuses.iter().all(|s| !s.downloaded && !s.downloading));
    }

    #[test]
    fn parakeet_is_ready_only_with_every_file() {
        let temp = TempStore::new();
        let model = find("parakeet-tdt-v3").unwrap();
        assert!(!temp.store.is_downloaded(model.id));
        temp.touch(model);
        assert!(temp.store.is_downloaded(model.id));
        std::fs::remove_file(temp.store.path(model).join(PARAKEET_FILES[1])).unwrap();
        assert!(!temp.store.is_downloaded(model.id));
        assert!(!temp.store.is_downloaded("no-such-model"));
    }

    #[test]
    fn delete_keeps_an_encoder_another_model_still_uses() {
        let temp = TempStore::new();
        let turbo = find("large-v3-turbo").unwrap();
        let compressed = find("large-v3-turbo-q5").unwrap();
        temp.touch(turbo);
        temp.touch(compressed);
        let encoder = temp.store.coreml_path(turbo);
        if let Some(encoder) = &encoder {
            std::fs::create_dir_all(encoder).unwrap();
            assert_eq!(temp.store.accelerator(turbo), Accelerator::Installed);
        }

        temp.store.delete(turbo.id).unwrap();
        assert!(!temp.store.is_downloaded(turbo.id));
        if let Some(encoder) = &encoder {
            assert!(encoder.is_dir(), "still used by the compressed model");
        }

        temp.store.delete(compressed.id).unwrap();
        if let Some(encoder) = &encoder {
            assert!(!encoder.exists());
        }
        // Deleting something that isn't installed is fine; unknown ids aren't.
        temp.store.delete(compressed.id).unwrap();
        assert!(temp.store.delete("no-such-model").is_err());
    }

    #[test]
    fn download_of_an_installed_model_needs_no_network_and_clears_its_entry() {
        let temp = TempStore::new();
        let model = find("tiny").unwrap();
        temp.touch(model);

        let result = tauri::async_runtime::block_on(temp.store.download(
            model.id,
            Some(false),
            |_| panic!("nothing to report"),
        ));
        assert_eq!(result, Ok(()));
        assert!(temp.store.active().is_empty());

        let unknown =
            tauri::async_runtime::block_on(temp.store.download("no-such-model", None, |_| {}));
        assert!(unknown.is_err());
    }

    #[test]
    fn a_second_download_of_the_same_model_is_refused() {
        let temp = TempStore::new();
        let flag = Arc::new(AtomicBool::new(false));
        temp.store.active().insert("tiny".into(), flag.clone());

        let result = tauri::async_runtime::block_on(temp.store.download("tiny", None, |_| {}));
        assert_eq!(result, Err("This model is already downloading".into()));
        // The refused attempt must not clear the running download's entry.
        assert!(temp.store.active().contains_key("tiny"));

        temp.store.cancel("tiny");
        assert!(flag.load(Ordering::Relaxed));
    }

    #[test]
    fn active_entry_is_removed_when_a_download_is_dropped() {
        let store = ModelStore::new(PathBuf::from("/models"));
        store
            .active()
            .insert("tiny".into(), Arc::new(AtomicBool::new(false)));
        drop(ActiveDownload {
            store: &store,
            id: "tiny",
        });
        assert!(store.active().is_empty());
    }

    #[test]
    fn temporary_names_extend_the_file_name() {
        assert_eq!(
            with_suffix(Path::new("/m/ggml-base.bin"), ".base.part"),
            PathBuf::from("/m/ggml-base.bin.base.part")
        );
        assert_eq!(
            with_suffix(Path::new("/m/enc.mlmodelc"), ".tiny.extracting"),
            PathBuf::from("/m/enc.mlmodelc.tiny.extracting")
        );
    }

    #[test]
    fn import_local_validates_and_installs_whisper_and_parakeet() {
        let temp = TempStore::new();
        let src_dir = temp.root.join("external");
        std::fs::create_dir_all(&src_dir).unwrap();

        let empty_file = src_dir.join("empty.bin");
        std::fs::write(&empty_file, b"").unwrap();
        assert!(temp.store.import_local("base", &empty_file).is_err());

        let valid_bin = src_dir.join("custom-base.bin");
        std::fs::write(&valid_bin, b"ggml-weights").unwrap();
        temp.store.import_local("base", &valid_bin).unwrap();
        assert!(temp.store.is_downloaded("base"));

        // Importing directly from inside models dir works idempotently.
        temp.store
            .import_local("base", &temp.store.path(find("base").unwrap()))
            .unwrap();

        let incomplete_dir = src_dir.join("parakeet-incomplete");
        std::fs::create_dir_all(&incomplete_dir).unwrap();
        std::fs::write(incomplete_dir.join(PARAKEET_FILES[0]), b"x").unwrap();
        assert!(
            temp.store
                .import_local("parakeet-tdt-v3", &incomplete_dir)
                .is_err()
        );

        let complete_dir = src_dir.join("parakeet-complete");
        std::fs::create_dir_all(&complete_dir).unwrap();
        for file in PARAKEET_FILES {
            std::fs::write(complete_dir.join(file), b"onnx-weights").unwrap();
        }
        temp.store
            .import_local("parakeet-tdt-v3", &complete_dir)
            .unwrap();
        assert!(temp.store.is_downloaded("parakeet-tdt-v3"));
    }

    #[test]
    fn tts_catalog_ids_are_unique_and_system_engine_is_always_ready() {
        let mut seen = std::collections::HashSet::new();
        for m in TTS_CATALOG {
            assert!(seen.insert(m.id), "duplicate tts model id: {}", m.id);
        }
        let temp = TempStore::new();
        let sys = find_tts("tts-system-local").unwrap();
        let piper = find_tts("piper-en-lessac-medium").unwrap();
        assert!(temp.store.is_tts_ready(sys));
        assert!(!temp.store.is_tts_ready(piper));
        let assets = temp.store.tts_assets(piper);
        assert_eq!(assets.len(), 2);
        for a in assets {
            std::fs::create_dir_all(a.dest.parent().unwrap()).unwrap();
            std::fs::write(&a.dest, b"onnx-data").unwrap();
        }
        assert!(temp.store.is_tts_ready(piper));
        temp.store.delete_tts("piper-en-lessac-medium").unwrap();
        assert!(!temp.store.is_tts_ready(piper));
    }
}
