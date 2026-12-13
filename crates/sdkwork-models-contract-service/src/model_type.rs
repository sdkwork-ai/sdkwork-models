//! Canonical admin AI-model type vocabulary.
//!
//! This module is the single source of truth for the model types the admin
//! model catalog accepts and persists. It replaces the two hand-maintained
//! lists that previously drifted apart:
//!
//! - the write validators in `sdkwork-models-catalog-service` (which rejected
//!   `rerank` / `moderation` even though the generated backend SDK declared
//!   them), and
//! - the persistence / read codecs in
//!   `sdkwork-models-catalog-repository-sqlx`.
//!
//! Wire values vs persisted capabilities:
//!
//! | wire value | persisted `ai_model.capability` | admin read label |
//! | --- | --- | --- |
//! | `chat` | 1 (`text`/`chat`) | `Chat` |
//! | `image` | 2 (`image`) | `Image` |
//! | `embedding` | 6 (`embedding`) | `Embedding` |
//! | `audio` | 3 (`audio`) | `Audio` |
//! | `video` | 5 (`video`) | `Video` |
//! | `rerank` | 7 (`rerank`) | `Embedding` |
//! | `moderation` | 1 (`text`/`chat`, normalized) | `Chat` |
//!
//! `rerank` and `moderation` read back inside the admin catalog's published
//! read-label enum (`Chat`, `Image`, `Audio`, `Embedding`, `Music`,
//! `SoundEffect`, `Video`) because a rerank model is an embedding-family model
//! and a moderation model is a chat-family model — the same capability→type
//! alignment the models PC catalog applies in `frontendCatalogAlignment.ts`.
//!
//! `music` and `sound_effect` are legacy server-only aliases: the generated
//! backend OpenAPI enum does not declare them, but the admin write path keeps
//! accepting them so models created through those types before the contract
//! was narrowed keep working.

/// Persisted capability codes (the `ai_model.capability` column).
///
/// The numeric values mirror the cloud router routing capability taxonomy; a
/// model must persist one of these values to stay routable.
pub const CAPABILITY_TEXT: i64 = 1;
pub const CAPABILITY_IMAGE: i64 = 2;
pub const CAPABILITY_AUDIO: i64 = 3;
pub const CAPABILITY_MUSIC: i64 = 4;
pub const CAPABILITY_VIDEO: i64 = 5;
pub const CAPABILITY_EMBEDDING: i64 = 6;
pub const CAPABILITY_RERANK: i64 = 7;
pub const CAPABILITY_DECISION: i64 = 9;

/// A model type the admin catalog can create, update, persist and read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AdminModelType {
    /// Text/chat/reasoning models (`chat`).
    Chat,
    /// Image generation/editing models (`image`).
    Image,
    /// Embedding models (`embedding`).
    Embedding,
    /// Speech/audio models (`audio`).
    Audio,
    /// Video models (`video`).
    Video,
    /// Reranking models (`rerank`). Persisted as the rerank capability and read
    /// back as the embedding-family admin label.
    Rerank,
    /// Content moderation models (`moderation`). Persisted as the chat
    /// capability and read back as the chat admin label.
    Moderation,
    /// Music generation models. Legacy server-only alias (`music`).
    Music,
    /// Sound-effect generation models. Legacy server-only alias (`sfx`).
    SoundEffect,
}

impl AdminModelType {
    /// Wire values declared by the generated backend OpenAPI authority
    /// (`AdminAiModelCreateRequest.type` / `AdminAiModelUpdateRequest.type`).
    ///
    /// The order matches the generated enum exactly so a contract test can
    /// compare both lists directly.
    pub const WIRE_TYPES: [Self; 7] = [
        Self::Chat,
        Self::Image,
        Self::Embedding,
        Self::Audio,
        Self::Video,
        Self::Rerank,
        Self::Moderation,
    ];

    /// Wire values as lowercase strings, in generated-enum order.
    pub const WIRE_CODES: [&'static str; 7] = [
        "chat", "image", "embedding", "audio", "video", "rerank", "moderation",
    ];

    /// Every type the admin catalog can persist, including the legacy aliases.
    pub const ALL: [Self; 9] = [
        Self::Chat,
        Self::Image,
        Self::Embedding,
        Self::Audio,
        Self::Video,
        Self::Rerank,
        Self::Moderation,
        Self::Music,
        Self::SoundEffect,
    ];

    /// Parse a wire value or one of the backward-compatible aliases.
    ///
    /// Accepts the generated enum values, the capitalised admin labels and the
    /// historical aliases the create/update validators accepted before the
    /// contract was narrowed.
    pub fn from_wire(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "chat" | "llm" | "text" => Some(Self::Chat),
            "image" | "images" => Some(Self::Image),
            "embedding" | "embeddings" => Some(Self::Embedding),
            "audio" | "speech" => Some(Self::Audio),
            "video" | "videos" => Some(Self::Video),
            "rerank" | "reranker" | "ranking" => Some(Self::Rerank),
            "moderation" => Some(Self::Moderation),
            "music" => Some(Self::Music),
            "sfx" | "soundeffect" | "sound_effect" | "sound_effects" | "sound effect"
            | "sound effects" => Some(Self::SoundEffect),
            _ => None,
        }
    }

    /// Capitalised admin label persisted with the model and returned by reads.
    pub fn label(self) -> &'static str {
        match self {
            Self::Chat => "Chat",
            Self::Image => "Image",
            Self::Embedding => "Embedding",
            Self::Audio => "Audio",
            Self::Video => "Video",
            Self::Rerank => "Rerank",
            Self::Moderation => "Moderation",
            Self::Music => "Music",
            Self::SoundEffect => "SoundEffect",
        }
    }

    /// Persisted `ai_model.capability` code.
    pub fn capability_code(self) -> i64 {
        match self {
            Self::Chat | Self::Moderation => CAPABILITY_TEXT,
            Self::Image => CAPABILITY_IMAGE,
            Self::Embedding => CAPABILITY_EMBEDDING,
            Self::Audio => CAPABILITY_AUDIO,
            Self::Video => CAPABILITY_VIDEO,
            Self::Rerank => CAPABILITY_RERANK,
            Self::Music | Self::SoundEffect => CAPABILITY_MUSIC,
        }
    }

    /// Code persisted in `ai_model_capability.capability_code`.
    ///
    /// Types that normalize into a canonical capability publish that
    /// capability's code: `moderation` normalizes to the chat capability and
    /// the legacy sound-effect alias publishes the shared music capability
    /// code the app catalog's `sfx` filter uses.
    pub fn capability_name(self) -> &'static str {
        match self {
            Self::Chat | Self::Moderation => "chat",
            Self::Image => "image",
            Self::Embedding => "embedding",
            Self::Audio => "audio",
            Self::Video => "video",
            Self::Rerank => "rerank",
            Self::Music => "music",
            Self::SoundEffect => "sfx",
        }
    }

    /// Billing meter for the input side of a model region price.
    pub fn input_billing_meter(self) -> &'static str {
        match self {
            Self::Image => "image_input_token",
            Self::Audio => "audio_input_second",
            Self::Embedding => "embedding_input_token",
            Self::Music | Self::SoundEffect | Self::Video => "api_request",
            Self::Rerank => "rerank_search",
            Self::Chat | Self::Moderation => "llm_input_token",
        }
    }

    /// Billing meter for the output side of a model region price.
    pub fn output_billing_meter(self) -> &'static str {
        match self {
            Self::Image => "image_output_token",
            Self::Audio => "audio_output_second",
            Self::Embedding => "api_result",
            Self::Music => "music_output_second",
            Self::SoundEffect => "sfx_result",
            Self::Video => "video_output_second",
            Self::Rerank => "rerank_document",
            Self::Chat | Self::Moderation => "llm_output_token",
        }
    }
}

/// Derive the admin read label from a persisted capability code and the
/// model's declared modalities.
///
/// The admin catalog read contract publishes a fixed label enum
/// (`Chat`, `Image`, `Audio`, `Embedding`, `Music`, `SoundEffect`, `Video`), so
/// capability codes that have no dedicated label map into the closest family:
/// rerank models read as `Embedding` and moderation models read as `Chat`.
pub fn read_label_for_capability(capability: Option<i64>, modalities: &[String]) -> &'static str {
    let has_modality = |names: &[&str]| {
        modalities
            .iter()
            .any(|modality| names.iter().any(|name| modality.eq_ignore_ascii_case(name)))
    };
    if has_modality(&["embedding", "embeddings"]) {
        return AdminModelType::Embedding.label();
    }
    if has_modality(&["sfx", "sound_effect", "sound_effects"]) {
        return AdminModelType::SoundEffect.label();
    }
    match capability {
        Some(CAPABILITY_IMAGE) => AdminModelType::Image.label(),
        Some(CAPABILITY_AUDIO) => AdminModelType::Audio.label(),
        Some(CAPABILITY_MUSIC) => AdminModelType::Music.label(),
        Some(CAPABILITY_VIDEO) => AdminModelType::Video.label(),
        Some(CAPABILITY_EMBEDDING) => AdminModelType::Embedding.label(),
        // Rerank models are embedding-family models for the published read
        // contract; they keep the distinct rerank capability for filtering.
        Some(CAPABILITY_RERANK) => AdminModelType::Embedding.label(),
        _ => AdminModelType::Chat.label(),
    }
}

/// Admin read labels a catalog list filter may select, in tab order.
///
/// These are exactly the labels [`read_label_for_capability`] can emit, so a
/// filter value always matches the type label shown on the returned rows.
/// `Rerank` and `Moderation` are create wire types without a dedicated read
/// label (they read back as `Embedding` / `Chat`) and are deliberately absent.
pub const READ_TYPE_LABELS: [&str; 7] = [
    "Chat", "Image", "Audio", "Video", "Embedding", "Music", "SoundEffect",
];

/// Resolve an admin catalog list `model_type` filter value to the canonical
/// read label it selects.
///
/// Accepts the published read-label enum values (`chat`, `image`, `audio`,
/// `video`, `embedding`, `music`, `sound-effect`) case-insensitively, plus
/// the capitalised labels and the `sfx` / `sound_effect` aliases the write
/// path accepts. Create-only wire types without a read label (`rerank`,
/// `moderation`) and unknown values return `None` so callers can reject the
/// query instead of silently widening it.
pub fn read_label_for_type_filter(value: &str) -> Option<&'static str> {
    let normalized = value.trim().to_ascii_lowercase();
    let model_type = if normalized == "sound-effect" {
        AdminModelType::SoundEffect
    } else {
        AdminModelType::from_wire(normalized.as_str())?
    };
    match model_type {
        AdminModelType::Chat
        | AdminModelType::Image
        | AdminModelType::Audio
        | AdminModelType::Video
        | AdminModelType::Embedding
        | AdminModelType::Music
        | AdminModelType::SoundEffect => Some(model_type.label()),
        AdminModelType::Rerank | AdminModelType::Moderation => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_types_match_the_generated_openapi_enum_order() {
        assert_eq!(
            AdminModelType::WIRE_CODES,
            ["chat", "image", "embedding", "audio", "video", "rerank", "moderation"]
        );
        let from_wire = AdminModelType::WIRE_TYPES.map(|model_type| {
            let wire = AdminModelType::from_wire(model_type.label()).expect("wire label parses");
            assert_eq!(wire, model_type);
            wire.capability_name()
        });
        assert_eq!(
            from_wire,
            ["chat", "image", "embedding", "audio", "video", "rerank", "chat"]
        );
    }

    #[test]
    fn from_wire_accepts_canonical_values_aliases_and_labels() {
        for (value, expected) in [
            ("chat", AdminModelType::Chat),
            ("LLM", AdminModelType::Chat),
            ("text", AdminModelType::Chat),
            ("Chat", AdminModelType::Chat),
            ("image", AdminModelType::Image),
            ("Images", AdminModelType::Image),
            ("embedding", AdminModelType::Embedding),
            ("embeddings", AdminModelType::Embedding),
            ("audio", AdminModelType::Audio),
            ("speech", AdminModelType::Audio),
            ("video", AdminModelType::Video),
            ("rerank", AdminModelType::Rerank),
            ("Reranker", AdminModelType::Rerank),
            ("ranking", AdminModelType::Rerank),
            ("moderation", AdminModelType::Moderation),
            ("Moderation", AdminModelType::Moderation),
            ("music", AdminModelType::Music),
            ("sfx", AdminModelType::SoundEffect),
            ("Sound Effect", AdminModelType::SoundEffect),
            ("sound_effects", AdminModelType::SoundEffect),
        ] {
            assert_eq!(
                AdminModelType::from_wire(value),
                Some(expected),
                "wire value {value}"
            );
        }
        for value in ["", "decision", "tool", "network", "audio_model"] {
            assert_eq!(AdminModelType::from_wire(value), None, "wire value {value}");
        }
    }

    #[test]
    fn capabilities_stay_routable_and_labels_stay_in_the_published_enum() {
        for model_type in AdminModelType::ALL {
            assert!(
                matches!(
                    model_type.capability_code(),
                    CAPABILITY_TEXT
                        | CAPABILITY_IMAGE
                        | CAPABILITY_AUDIO
                        | CAPABILITY_MUSIC
                        | CAPABILITY_VIDEO
                        | CAPABILITY_EMBEDDING
                        | CAPABILITY_RERANK
                ),
                "{} persisted capability must be routable",
                model_type.label()
            );
        }
        assert_eq!(AdminModelType::Rerank.capability_code(), CAPABILITY_RERANK);
        assert_eq!(AdminModelType::Moderation.capability_code(), CAPABILITY_TEXT);
        assert_eq!(AdminModelType::Moderation.capability_name(), "chat");
        assert_eq!(AdminModelType::Music.capability_code(), CAPABILITY_MUSIC);
        assert_eq!(
            AdminModelType::SoundEffect.capability_code(),
            CAPABILITY_MUSIC
        );
    }

    #[test]
    fn read_label_keeps_the_published_enum_and_maps_rerank_to_embedding() {
        let modalities = |values: &[&str]| values.iter().map(|value| value.to_string()).collect::<Vec<_>>();
        let published = [
            "Chat", "Image", "Audio", "Embedding", "Music", "SoundEffect", "Video",
        ];
        for model_type in AdminModelType::ALL {
            let label = read_label_for_capability(
                Some(model_type.capability_code()),
                &modalities(&[model_type.capability_name()]),
            );
            // The published read enum is pinned: the new rerank/moderation
            // capabilities must never leak into it.
            assert!(
                published.contains(&label),
                "{} reads as {label}, outside the published enum",
                model_type.label()
            );
        }
        assert_eq!(
            read_label_for_capability(Some(CAPABILITY_RERANK), &modalities(&["rerank"])),
            "Embedding"
        );
        assert_eq!(
            read_label_for_capability(Some(CAPABILITY_TEXT), &modalities(&["text"])),
            "Chat"
        );
        assert_eq!(
            read_label_for_capability(Some(CAPABILITY_EMBEDDING), &modalities(&["text"])),
            "Embedding"
        );
        assert_eq!(
            read_label_for_capability(Some(CAPABILITY_MUSIC), &modalities(&["sfx"])),
            "SoundEffect"
        );
    }

    #[test]
    fn billing_meters_are_declared_for_every_type() {
        for model_type in AdminModelType::ALL {
            assert!(!model_type.input_billing_meter().is_empty());
            assert!(!model_type.output_billing_meter().is_empty());
            assert_ne!(
                model_type.input_billing_meter(),
                model_type.output_billing_meter(),
                "{} input and output meters must differ",
                model_type.label()
            );
        }
        assert_eq!(AdminModelType::Rerank.input_billing_meter(), "rerank_search");
        assert_eq!(
            AdminModelType::Rerank.output_billing_meter(),
            "rerank_document"
        );
        // Moderation normalizes into chat billing.
        assert_eq!(
            AdminModelType::Moderation.input_billing_meter(),
            "llm_input_token"
        );
    }

    #[test]
    fn read_type_labels_match_the_filterable_admin_types() {
        let expected = [
            AdminModelType::Chat.label(),
            AdminModelType::Image.label(),
            AdminModelType::Audio.label(),
            AdminModelType::Video.label(),
            AdminModelType::Embedding.label(),
            AdminModelType::Music.label(),
            AdminModelType::SoundEffect.label(),
        ];
        assert_eq!(READ_TYPE_LABELS, expected);
    }

    #[test]
    fn type_filter_resolves_only_published_read_labels() {
        for (value, expected) in [
            ("chat", "Chat"),
            ("Image", "Image"),
            ("audio", "Audio"),
            ("video", "Video"),
            ("embedding", "Embedding"),
            ("music", "Music"),
            ("sound-effect", "SoundEffect"),
            ("SoundEffect", "SoundEffect"),
            ("sfx", "SoundEffect"),
            (" sound_effect ", "SoundEffect"),
        ] {
            assert_eq!(
                read_label_for_type_filter(value),
                Some(expected),
                "filter value {value}"
            );
            assert!(
                READ_TYPE_LABELS.contains(&expected),
                "{expected} must be a selectable read-type tab label"
            );
        }
        // Create-only wire types have no dedicated read label, so they must
        // never widen a list filter into their family silently.
        for value in ["rerank", "moderation", "decision", "unknown", ""] {
            assert_eq!(
                read_label_for_type_filter(value),
                None,
                "filter value {value}"
            );
        }
    }
}
