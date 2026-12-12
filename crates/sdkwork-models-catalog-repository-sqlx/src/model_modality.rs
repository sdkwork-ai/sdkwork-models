//! Persisted model capability / modality codec.
//!
//! The canonical admin model-type vocabulary (wire values, admin labels,
//! persisted capability codes and billing meters) lives in
//! `sdkwork_models_contract_service::model_type::AdminModelType`. This module
//! keeps the wider modality filter codec used by the public/app catalog query,
//! and re-exports the canonical capability codes under their historical
//! `MODALITY_*` names so existing callers keep one source of truth.

use sdkwork_models_contract_service::AdminModelType;

pub use sdkwork_models_contract_service::{
    CAPABILITY_AUDIO as MODALITY_AUDIO, CAPABILITY_DECISION as MODALITY_DECISION,
    CAPABILITY_EMBEDDING as MODALITY_EMBEDDING, CAPABILITY_IMAGE as MODALITY_IMAGE,
    CAPABILITY_MUSIC as MODALITY_MUSIC, CAPABILITY_RERANK as MODALITY_RERANK,
    CAPABILITY_TEXT as MODALITY_TEXT, CAPABILITY_VIDEO as MODALITY_VIDEO,
};

pub fn code_from_text(value: Option<&str>) -> Option<i64> {
    match value.unwrap_or("").trim().to_ascii_lowercase().as_str() {
        "llm" | "text" | "chat" => Some(MODALITY_TEXT),
        "image" | "images" => Some(MODALITY_IMAGE),
        "audio" | "speech" | "voice" | "transcription" | "tts" | "stt" => Some(MODALITY_AUDIO),
        "music" | "sfx" | "soundeffect" | "sound_effect" | "sound_effects" => Some(MODALITY_MUSIC),
        "video" | "videos" => Some(MODALITY_VIDEO),
        "embedding" | "embeddings" => Some(MODALITY_EMBEDDING),
        "rerank" | "reranker" | "ranking" => Some(MODALITY_RERANK),
        "decision" => Some(MODALITY_DECISION),
        // Moderation normalizes into the chat capability, exactly like the
        // admin write path persists it.
        "moderation" => Some(MODALITY_TEXT),
        _ => None,
    }
}

pub fn label(value: Option<i64>) -> &'static str {
    match value {
        Some(MODALITY_IMAGE) => "image",
        Some(MODALITY_AUDIO) => "audio",
        Some(MODALITY_MUSIC) => "music",
        Some(MODALITY_VIDEO) => "video",
        Some(MODALITY_EMBEDDING) => "embedding",
        Some(MODALITY_RERANK) => "rerank",
        Some(MODALITY_DECISION) => "decision",
        Some(MODALITY_TEXT) => "text",
        _ => "unknown",
    }
}

pub fn ranking_label(value: Option<i64>) -> &'static str {
    match value {
        Some(MODALITY_IMAGE) => "Image",
        Some(MODALITY_AUDIO) => "Audio",
        Some(MODALITY_MUSIC) => "Music",
        Some(MODALITY_VIDEO) => "Video",
        Some(MODALITY_EMBEDDING) => "Embedding",
        Some(MODALITY_RERANK) => "Rerank",
        Some(MODALITY_DECISION) => "Decision",
        // Missing modality on legacy snapshots is overwhelmingly chat;
        // keep the historical LLM label for it. Explicitly persisted
        // non-chat capability codes (tool/storage/…) must never be
        // relabeled as LLM: emit "unknown" so ranking consumers drop
        // them instead of listing them as language models.
        Some(MODALITY_TEXT) | None => "LLM",
        _ => "unknown",
    }
}

/// Persisted capability code for an admin model type (label or wire value).
///
/// The allowed set is derived from the canonical [`AdminModelType`]; unknown
/// labels fall back to the text/chat capability, and the catalog-only
/// `Decision` capability keeps its persisted code for imported models.
pub fn model_type_capability_code(model_type: &str) -> i32 {
    if let Some(model_type) = AdminModelType::from_wire(model_type) {
        return model_type.capability_code() as i32;
    }
    if model_type.trim().eq_ignore_ascii_case("decision") {
        return MODALITY_DECISION as i32;
    }
    MODALITY_TEXT as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_model_types_map_to_their_canonical_capability_codes() {
        for (label, expected) in [
            ("Chat", MODALITY_TEXT as i32),
            ("Image", MODALITY_IMAGE as i32),
            ("Audio", MODALITY_AUDIO as i32),
            ("Embedding", MODALITY_EMBEDDING as i32),
            ("Music", MODALITY_MUSIC as i32),
            ("SoundEffect", MODALITY_MUSIC as i32),
            ("Video", MODALITY_VIDEO as i32),
            ("Rerank", MODALITY_RERANK as i32),
            ("Moderation", MODALITY_TEXT as i32),
        ] {
            assert_eq!(model_type_capability_code(label), expected, "{label}");
        }
        // Wire values are accepted too, so the list filter and the write
        // validators share the same vocabulary.
        assert_eq!(
            model_type_capability_code("rerank"),
            MODALITY_RERANK as i32
        );
        assert_eq!(
            model_type_capability_code("moderation"),
            MODALITY_TEXT as i32
        );
        assert_eq!(
            model_type_capability_code("decision"),
            MODALITY_DECISION as i32
        );
        assert_eq!(model_type_capability_code("unknown"), MODALITY_TEXT as i32);
    }

    #[test]
    fn ranking_label_never_relabels_specialized_capabilities_as_llm() {
        assert_eq!(ranking_label(Some(MODALITY_DECISION)), "Decision");
        assert_eq!(ranking_label(Some(MODALITY_TEXT)), "LLM");
        assert_eq!(ranking_label(None), "LLM");
        // Tool/storage codes have no ranking tab; the explicit unknown
        // label lets consumers drop them instead of showing them as LLMs.
        assert_eq!(ranking_label(Some(8)), "unknown");
        assert_eq!(ranking_label(Some(0)), "unknown");
    }

    #[test]
    fn modality_filter_codec_accepts_moderation_and_rerank() {
        assert_eq!(code_from_text(Some("moderation")), Some(MODALITY_TEXT));
        assert_eq!(code_from_text(Some("Rerank")), Some(MODALITY_RERANK));
        assert_eq!(code_from_text(Some("decision")), Some(MODALITY_DECISION));
        assert_eq!(code_from_text(Some("nope")), None);
    }
}
