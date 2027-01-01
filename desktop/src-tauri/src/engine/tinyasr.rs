//! Telegram TinyASR (quantized INT4 Zipformer/Zapformer + Silero VAD + TinyLID).

use std::path::Path;

pub struct TinyAsr {
    models: ::tinyasr::Models,
    lid: Option<::tinyasr::lid::Model>,
}

impl TinyAsr {
    /// Loads the `.tzf` recognizer and companion files (`silero_vad.onnx`,
    /// optional `tinylid.bin` and `tinypar.tpar`) from the same directory.
    pub fn load(asr_path: &Path) -> Result<Self, String> {
        let dir = asr_path.parent().ok_or("Invalid TinyASR model path")?;
        let vad_path = dir.join("silero_vad.onnx");
        let mut models = ::tinyasr::Models::load_file(asr_path, &vad_path)
            .map_err(|e| format!("Couldn't load TinyASR model: {e}"))?;

        let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(4));
        models.set_threads(threads);

        let para_path = dir.join("tinypar.tpar");
        if para_path.is_file()
            && let Err(e) = models.set_para_file(Some(&para_path))
        {
            eprintln!("[tinyasr] couldn't load tinypar: {e}");
        }

        let lid = load_lid(&dir.join("tinylid.bin"), &vad_path, threads);
        Ok(Self { models, lid })
    }

    pub fn transcribe(&mut self, samples: &[f32], language: &str) -> Result<String, String> {
        if samples.is_empty() {
            return Ok(String::new());
        }
        let lang = self.pick_language(samples, language)?;
        let mut tr = ::tinyasr::Transcription::new(&self.models, &lang, ::tinyasr::DEFAULT_BEAM)?;
        tr.push(samples);
        tr.finish();
        Ok(join_words(tr.flatten()))
    }

    fn pick_language(&self, samples: &[f32], language: &str) -> Result<String, String> {
        let langs = self.models.langs();
        if language != "auto"
            && let Some(code) = langs.iter().copied().find(|code| {
                code.eq_ignore_ascii_case(language)
                    || code
                        .split(['-', '_'])
                        .next()
                        .is_some_and(|base| base.eq_ignore_ascii_case(language))
            })
        {
            return Ok(code.to_string());
        }
        if langs.len() > 1
            && let Some(lid) = &self.lid
            && let Some((detected, _)) = lid.detect(samples, &langs)
        {
            return Ok(detected);
        }
        langs
            .first()
            .copied()
            .map(str::to_string)
            .ok_or_else(|| "TinyASR model has no languages".into())
    }
}

fn load_lid(lid_path: &Path, vad_path: &Path, threads: usize) -> Option<::tinyasr::lid::Model> {
    if !lid_path.is_file() {
        return None;
    }
    let bytes = std::fs::read(lid_path).ok()?;
    let mut model = ::tinyasr::lid::Model::from_bytes(&bytes).ok()?;
    if let Ok(vad_bytes) = std::fs::read(vad_path) {
        let _ = model.set_vad(&vad_bytes);
    }
    model.set_threads(threads);
    Some(model)
}

fn join_words(words: impl IntoIterator<Item = ::tinyasr::Word>) -> String {
    let mut out = String::new();
    for word in words {
        if !out.is_empty() && !word.join && !out.ends_with(['\n', ' ']) {
            out.push(' ');
        }
        out.push_str(&word.text);
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::join_words;
    use ::tinyasr::Word;

    fn w(text: &str, join: bool) -> Word {
        Word {
            text: text.into(),
            start: 0.0,
            end: 0.1,
            join,
        }
    }

    #[test]
    fn joins_words_respecting_join_flag_and_newlines() {
        let text = join_words([
            w("Hello", false),
            w("world.", false),
            w("\n\n", true),
            w("Next", false),
            w("line", false),
        ]);
        assert_eq!(text, "Hello world.\n\nNext line");
    }
}
