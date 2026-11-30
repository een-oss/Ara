//! Speech-input packs: the same whisper.cpp models the phone downloads.
//!
//! The catalog here is the phone's `assets/voice_packs.json` translated into
//! Rust, with the same ids, sizes and SHA-256 values, so a pack installed on one
//! platform is the same file on the other. The download, resume and checksum
//! work is not duplicated: [`install`] hands the pack to the model store, which
//! already downloads, verifies the SHA-256, deletes a corrupt file and resumes.

use ara_core_api::{AraError, AraResult};
use ara_model_manager::{ModelStore, StoragePolicy};
use ara_model_registry::{ModelFormat, ModelSpec};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// One downloadable speech model.
pub struct VoicePack {
    pub id: &'static str,
    pub display_name_en: &'static str,
    /// `quality` or `light`.
    pub tier: &'static str,
    pub model_file: &'static str,
    pub file_size_bytes: u64,
    /// Lower-case hex SHA-256 of the model file.
    pub sha256: &'static str,
    pub source_url: &'static str,
    pub languages: &'static [&'static str],
    pub recommended: bool,
    pub min_free_ram_bytes: u64,
}

/// The phone's catalog, unchanged: whisper.cpp, MIT, from ggerganov/whisper.cpp.
pub const PACKS: &[VoicePack] = &[
    VoicePack {
        id: "whisper-base-q5_1",
        display_name_en: "High-quality voice",
        tier: "quality",
        model_file: "ggml-base-q5_1.bin",
        file_size_bytes: 59_707_625,
        sha256: "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898",
        source_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base-q5_1.bin",
        languages: &["ar", "en", "tr", "es", "auto"],
        recommended: true,
        min_free_ram_bytes: 805_306_368,
    },
    VoicePack {
        id: "whisper-tiny-q5_1",
        display_name_en: "Light voice (weaker devices)",
        tier: "light",
        model_file: "ggml-tiny-q5_1.bin",
        file_size_bytes: 32_152_673,
        sha256: "818710568da3ca15689e31a743197b520007872ff9576237bda97bd1b469c3d7",
        source_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny-q5_1.bin",
        languages: &["ar", "en", "tr", "es", "auto"],
        recommended: false,
        min_free_ram_bytes: 402_653_184,
    },
];

/// The pack with this id, if the catalog has it.
pub fn pack(id: &str) -> Option<&'static VoicePack> {
    PACKS.iter().find(|p| p.id == id)
}

/// The pack to offer first: the recommended one.
pub fn recommended() -> &'static VoicePack {
    PACKS
        .iter()
        .find(|p| p.recommended)
        .unwrap_or(&PACKS[0])
}

impl VoicePack {
    /// The pack as a model spec, so the model store can download and verify it
    /// with the code that already does that for chat models.
    pub fn spec(&self) -> ModelSpec {
        ModelSpec {
            id: self.id.to_string(),
            display_name: self.display_name_en.to_string(),
            version: "1".to_string(),
            format: ModelFormat::Gguf,
            quantization: "Q5_1".to_string(),
            parameters_b: 0.0,
            file_size_bytes: self.file_size_bytes,
            kv_bytes_per_token: 0,
            runtime_overhead_bytes: self.min_free_ram_bytes,
            max_context: 0,
            default_context: 0,
            languages: self.languages.iter().map(|l| l.to_string()).collect::<BTreeSet<_>>(),
            capabilities: BTreeSet::new(),
            license: "MIT".to_string(),
            source_url: self.source_url.to_string(),
            sha256: Some(self.sha256.to_string()),
        }
    }

    /// Size as a person reads it, for the "download this?" line shown before a
    /// download starts.
    pub fn size_label(&self) -> String {
        human_size(self.file_size_bytes)
    }
}

/// Bytes as MB with no decimals, the way the phone shows a pack size.
pub fn human_size(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    format!("{mb:.0} MB")
}

/// Download and verify a pack into `store`. Nothing is downloaded until this is
/// called, and the caller only calls it after the user taps install.
pub fn install(
    pack: &VoicePack,
    store: &ModelStore,
    policy: &StoragePolicy,
    cancel: &ara_core_api::CancellationToken,
    on_progress: &mut dyn FnMut(u64, u64),
) -> AraResult<PathBuf> {
    if !pack.source_url.starts_with("https://") {
        return Err(AraError::InvalidInput("pack source must be https".into()));
    }
    let spec = pack.spec();
    let mut progress = |p: ara_model_manager::Progress| on_progress(p.downloaded, p.total);
    store.download(&spec, policy, cancel, &mut progress)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_matches_the_phone_numbers() {
        assert_eq!(PACKS.len(), 2);
        let base = pack("whisper-base-q5_1").expect("base pack");
        assert_eq!(base.file_size_bytes, 59_707_625);
        assert_eq!(
            base.sha256,
            "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898"
        );
        let tiny = pack("whisper-tiny-q5_1").expect("tiny pack");
        assert_eq!(tiny.file_size_bytes, 32_152_673);
        assert_eq!(
            tiny.sha256,
            "818710568da3ca15689e31a743197b520007872ff9576237bda97bd1b469c3d7"
        );
    }

    #[test]
    fn every_pack_has_an_https_source_and_a_checksum() {
        for p in PACKS {
            assert!(p.source_url.starts_with("https://"), "{} source", p.id);
            assert_eq!(p.sha256.len(), 64, "{} checksum length", p.id);
            assert!(p.sha256.chars().all(|c| c.is_ascii_hexdigit()), "{} checksum", p.id);
        }
    }

    #[test]
    fn spec_carries_the_checksum_and_the_size() {
        let spec = recommended().spec();
        assert_eq!(spec.id, "whisper-base-q5_1");
        assert_eq!(spec.file_size_bytes, 59_707_625);
        assert!(spec.sha256.is_some());
        assert!(spec.languages.contains("ar"));
    }

    #[test]
    fn size_reads_in_megabytes() {
        assert_eq!(human_size(59_707_625), "57 MB");
        assert_eq!(human_size(32_152_673), "31 MB");
    }
}
