use sdkwork_models_contract_service::{AdminModelType, ListAdminAiModelsQuery};

pub const LIST_MODELS_BASE_WHERE_POSTGRES: &str = r#"
        WHERE (m.tenant_id = 0 OR m.tenant_id = $1)
          AND (m.organization_id = 0 OR m.organization_id = $2)
          AND m.deleted_at IS NULL
          AND NOT EXISTS (
              SELECT 1
              FROM ai_model tenant_model
              WHERE tenant_model.tenant_id = $3
                AND tenant_model.organization_id = $4
                AND tenant_model.model = m.model
                AND tenant_model.id <> m.id
                AND tenant_model.deleted_at IS NULL
          )
          AND ($5::text IS NULL OR m.vendor_id::text = $5)
          AND (cardinality($6::text[]) = 0 OR m.vendor_code = ANY($6))
          AND (
              $7::text IS NULL
              OR m.display_name ILIKE $7
              OR m.model ILIKE $7
              OR m.vendor_code ILIKE $7
              OR COALESCE(m.catalog_key, '') ILIKE $7
          )
          AND (cardinality($8::int[]) = 0 OR m.capability = ANY($8))
          AND ($9::int IS NULL OR m.status = $9)
          AND (
              cardinality($10::text[]) = 0
              -- jsonb `?|` keeps the predicate index-served by the
              -- `idx_ai_model_modalities_gin` GIN index; imported values are
              -- stored lowercase, and the query normalizes its filter values
              -- the same way.
              OR m.modalities ?| $10::text[]
          )
          AND (cardinality($11::int[]) = 0 OR m.release_stage = ANY($11))
          AND ($12::int IS NULL OR m.shelf_state = $12)
          AND ($13::int IS NULL OR m.routing_state = $13)
          AND (
              $16::text IS NULL
              -- Mirrors `read_label_for_capability` in the contract service:
              -- embedding/sfx modalities win over the persisted capability,
              -- rerank (7) reads as Embedding, and every other capability
              -- (including NULL) reads as Chat.
              OR CASE
                  WHEN m.modalities ?| ARRAY['embedding', 'embeddings'] THEN 'Embedding'
                  WHEN m.modalities ?| ARRAY['sfx', 'sound_effect', 'sound_effects'] THEN 'SoundEffect'
                  WHEN m.capability = 2 THEN 'Image'
                  WHEN m.capability = 3 THEN 'Audio'
                  WHEN m.capability = 4 THEN 'Music'
                  WHEN m.capability = 5 THEN 'Video'
                  WHEN m.capability IN (6, 7) THEN 'Embedding'
                  ELSE 'Chat'
              END = $16
          )
        ORDER BY
          m.created_at DESC,
          m.id DESC
        LIMIT $14 OFFSET $15
        "#;

pub const LIST_MODELS_COUNT_WHERE_POSTGRES: &str = r#"
        WHERE (m.tenant_id = 0 OR m.tenant_id = $1)
          AND (m.organization_id = 0 OR m.organization_id = $2)
          AND m.deleted_at IS NULL
          AND NOT EXISTS (
              SELECT 1
              FROM ai_model tenant_model
              WHERE tenant_model.tenant_id = $3
                AND tenant_model.organization_id = $4
                AND tenant_model.model = m.model
                AND tenant_model.id <> m.id
                AND tenant_model.deleted_at IS NULL
          )
          AND ($5::text IS NULL OR m.vendor_id::text = $5)
          AND (cardinality($6::text[]) = 0 OR m.vendor_code = ANY($6))
          AND (
              $7::text IS NULL
              OR m.display_name ILIKE $7
              OR m.model ILIKE $7
              OR m.vendor_code ILIKE $7
              OR COALESCE(m.catalog_key, '') ILIKE $7
          )
          AND (cardinality($8::int[]) = 0 OR m.capability = ANY($8))
          AND ($9::int IS NULL OR m.status = $9)
          AND (
              cardinality($10::text[]) = 0
              -- Same index-served containment predicate as the page query.
              OR m.modalities ?| $10::text[]
          )
          AND (cardinality($11::int[]) = 0 OR m.release_stage = ANY($11))
          AND ($12::int IS NULL OR m.shelf_state = $12)
          AND ($13::int IS NULL OR m.routing_state = $13)
          AND (
              $14::text IS NULL
              -- Same read-label CASE as the page query (see
              -- LIST_MODELS_BASE_WHERE_POSTGRES).
              OR CASE
                  WHEN m.modalities ?| ARRAY['embedding', 'embeddings'] THEN 'Embedding'
                  WHEN m.modalities ?| ARRAY['sfx', 'sound_effect', 'sound_effects'] THEN 'SoundEffect'
                  WHEN m.capability = 2 THEN 'Image'
                  WHEN m.capability = 3 THEN 'Audio'
                  WHEN m.capability = 4 THEN 'Music'
                  WHEN m.capability = 5 THEN 'Video'
                  WHEN m.capability IN (6, 7) THEN 'Embedding'
                  ELSE 'Chat'
              END = $14
          )
        "#;

pub const LIST_MODELS_BASE_WHERE_SQLITE: &str = r#"
        WHERE (m.tenant_id = 0 OR m.tenant_id = ?)
          AND (m.organization_id = 0 OR m.organization_id = ?)
          AND m.deleted_at IS NULL
          AND NOT EXISTS (
              SELECT 1
              FROM ai_model tenant_model
              WHERE tenant_model.tenant_id = ?
                AND tenant_model.organization_id = ?
                AND tenant_model.model = m.model
                AND tenant_model.id <> m.id
                AND tenant_model.deleted_at IS NULL
          )
          AND (? IS NULL OR m.vendor_id = ?)
          AND (
              ? IS NULL
              OR lower(m.display_name) LIKE lower(?)
              OR lower(m.model) LIKE lower(?)
              OR lower(m.vendor_code) LIKE lower(?)
              OR lower(COALESCE(m.catalog_key, '')) LIKE lower(?)
          )
          AND (? IS NULL OR m.status = ?)
          AND (? IS NULL OR m.shelf_state = ?)
          AND (? IS NULL OR m.routing_state = ?)
        "#;

pub const LIST_MODELS_ORDER_PAGE_SQLITE: &str = r#"
        ORDER BY
          m.created_at DESC,
          m.id DESC
        LIMIT ? OFFSET ?
        "#;

pub const LIST_MODELS_COUNT_WHERE_SQLITE: &str = r#"
        WHERE (m.tenant_id = 0 OR m.tenant_id = ?)
          AND (m.organization_id = 0 OR m.organization_id = ?)
          AND m.deleted_at IS NULL
          AND NOT EXISTS (
              SELECT 1
              FROM ai_model tenant_model
              WHERE tenant_model.tenant_id = ?
                AND tenant_model.organization_id = ?
                AND tenant_model.model = m.model
                AND tenant_model.id <> m.id
                AND tenant_model.deleted_at IS NULL
          )
          AND (? IS NULL OR m.vendor_id = ?)
          AND (
              ? IS NULL
              OR lower(m.display_name) LIKE lower(?)
              OR lower(m.model) LIKE lower(?)
              OR lower(m.vendor_code) LIKE lower(?)
              OR lower(COALESCE(m.catalog_key, '')) LIKE lower(?)
          )
          AND (? IS NULL OR m.status = ?)
          AND (? IS NULL OR m.shelf_state = ?)
          AND (? IS NULL OR m.routing_state = ?)
        "#;

pub fn normalized_search_pattern(query: &ListAdminAiModelsQuery) -> Option<String> {
    query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

pub fn normalized_vendor_codes(query: &ListAdminAiModelsQuery) -> Vec<String> {
    let mut values = query
        .vendor_codes
        .iter()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    values.sort();
    values.dedup();
    values
}

pub fn normalized_type_label(query: &ListAdminAiModelsQuery) -> Option<&str> {
    query
        .type_label
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

pub fn normalized_modalities(query: &ListAdminAiModelsQuery) -> Vec<String> {
    let mut values = query
        .modalities
        .iter()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    values.sort();
    values.dedup();
    values
}

pub fn normalized_release_stages(query: &ListAdminAiModelsQuery) -> Vec<i32> {
    let mut values = query.release_stages.clone();
    values.sort_unstable();
    values.dedup();
    values
}

pub fn optional_non_empty(value: &Option<String>) -> Option<&str> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

pub fn capability_codes_from_model_types(value: Option<&str>) -> Vec<i32> {
    value
        .map(|raw| {
            raw.split(',')
                .filter_map(|segment| {
                    let trimmed = segment.trim();
                    if trimmed.is_empty() {
                        None
                    } else if let Some(model_type) = AdminModelType::from_wire(trimmed) {
                        // The admin model-type vocabulary is the canonical
                        // source: rerank and moderation resolve here instead of
                        // silently collapsing into the text capability.
                        Some(model_type.capability_code() as i32)
                    } else {
                        Some(
                            crate::model_modality::code_from_text(Some(trimmed))
                                .map(|value| value as i32)
                                .unwrap_or_else(|| {
                                    crate::model_modality::model_type_capability_code(trimmed)
                                }),
                        )
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_codes_from_model_types_parses_admin_labels() {
        let codes = capability_codes_from_model_types(Some("Chat,Image,Embedding"));
        assert_eq!(codes, vec![1, 2, 6]);
        let lowercase_codes = capability_codes_from_model_types(Some("chat,image,embedding"));
        assert_eq!(lowercase_codes, vec![1, 2, 6]);
    }

    #[test]
    fn capability_codes_from_model_types_accepts_rerank_and_moderation() {
        // Rerank keeps its distinct capability code; moderation normalizes into
        // the chat capability the same way the write path persists it.
        let codes = capability_codes_from_model_types(Some("Rerank,Moderation"));
        assert_eq!(codes, vec![7, 1]);
        let labels =
            capability_codes_from_model_types(Some("Chat,Image,Embedding,Rerank,Moderation"));
        assert_eq!(labels, vec![1, 2, 6, 7, 1]);
    }

    #[test]
    fn capability_codes_from_model_types_keeps_legacy_aliases() {
        let codes = capability_codes_from_model_types(Some("Chat,Music,SoundEffect,Video"));
        assert_eq!(codes, vec![1, 4, 4, 5]);
        let aliases = capability_codes_from_model_types(Some("sfx,text,audio,decision"));
        assert_eq!(aliases, vec![4, 1, 3, 9]);
    }

    #[test]
    fn normalized_vendor_codes_trims_sorts_and_deduplicates() {
        let query = ListAdminAiModelsQuery {
            subject: sdkwork_models_contract_service::AdminModelSubject {
                tenant_id: 1,
                organization_id: 0,
                operator_id: 1,
                operator_type: 1,
            },
            vendor_id: None,
            vendor_codes: vec![
                " OpenAI ".to_owned(),
                "anthropic".to_owned(),
                "openai".to_owned(),
            ],
            q: None,
            model_types: None,
            type_label: None,
            status: None,
            release_stages: Vec::new(),
            shelf_state: None,
            routing_state: None,
            modalities: Vec::new(),
            page_size: None,
            offset: None,
        };

        assert_eq!(
            normalized_vendor_codes(&query),
            vec!["anthropic".to_owned(), "openai".to_owned()]
        );
    }

    #[test]
    fn normalized_modalities_trims_sorts_and_deduplicates() {
        let query = ListAdminAiModelsQuery {
            subject: sdkwork_models_contract_service::AdminModelSubject {
                tenant_id: 1,
                organization_id: 0,
                operator_id: 1,
                operator_type: 1,
            },
            vendor_id: None,
            vendor_codes: Vec::new(),
            q: None,
            model_types: None,
            type_label: Some("SoundEffect".to_owned()),
            status: Some("active".to_owned()),
            release_stages: vec![2, 1, 2],
            shelf_state: Some(1),
            routing_state: Some(1),
            modalities: vec![" Text ".to_owned(), "image".to_owned(), "text".to_owned()],
            page_size: None,
            offset: None,
        };

        assert_eq!(
            normalized_modalities(&query),
            vec!["image".to_owned(), "text".to_owned()]
        );
        assert_eq!(normalized_release_stages(&query), vec![1, 2]);
        assert_eq!(normalized_type_label(&query), Some("SoundEffect"));
    }

    #[test]
    fn type_label_predicate_mirrors_the_published_read_label_mapping() {
        // The CASE must stay in lockstep with `read_label_for_capability`:
        // modality checks (embedding, then sfx) precede the capability
        // match, rerank (7) folds into Embedding, and the default is Chat.
        for sql in [
            LIST_MODELS_BASE_WHERE_POSTGRES,
            LIST_MODELS_COUNT_WHERE_POSTGRES,
        ] {
            let embedding_at = sql
                .find("ARRAY['embedding', 'embeddings']")
                .expect("embedding modality check");
            let sfx_at = sql
                .find("ARRAY['sfx', 'sound_effect', 'sound_effects']")
                .expect("sfx modality check");
            let rerank_at = sql
                .find("m.capability IN (6, 7) THEN 'Embedding'")
                .expect("rerank capability folds into Embedding");
            assert!(embedding_at < sfx_at && sfx_at < rerank_at, "{sql}");
            assert!(sql.contains("ELSE 'Chat'"), "{sql}");
            let order_at = sql.find("ORDER BY").unwrap_or(usize::MAX);
            assert!(
                embedding_at < order_at,
                "type filter precedes paging: {sql}"
            );
        }
        assert!(LIST_MODELS_BASE_WHERE_POSTGRES.contains("$16::text IS NULL"));
        assert!(LIST_MODELS_COUNT_WHERE_POSTGRES.contains("$14::text IS NULL"));
    }

    #[test]
    fn public_lifecycle_filters_precede_latest_first_page_selection() {
        let lifecycle = [
            "m.status = $9",
            "m.release_stage = ANY($11)",
            "m.shelf_state = $12",
            "m.routing_state = $13",
        ];
        let order_position = LIST_MODELS_BASE_WHERE_POSTGRES
            .find("ORDER BY")
            .expect("latest-first ordering");
        let limit_position = LIST_MODELS_BASE_WHERE_POSTGRES
            .find("LIMIT $14 OFFSET $15")
            .expect("SQL pagination");
        for predicate in lifecycle {
            let position = LIST_MODELS_BASE_WHERE_POSTGRES
                .find(predicate)
                .unwrap_or_else(|| panic!("missing lifecycle predicate: {predicate}"));
            assert!(position < order_position);
            assert!(position < limit_position);
        }
        assert_latest_first_page_order(LIST_MODELS_BASE_WHERE_POSTGRES);
        assert_latest_first_page_order(LIST_MODELS_ORDER_PAGE_SQLITE);
    }

    #[test]
    fn default_model_page_order_is_created_at_desc_then_id_desc() {
        for sql in [
            LIST_MODELS_BASE_WHERE_POSTGRES,
            LIST_MODELS_ORDER_PAGE_SQLITE,
        ] {
            let order_at = sql.find("ORDER BY").expect("ORDER BY clause");
            let clause = &sql[order_at..];
            let created_at_at = clause
                .find("m.created_at DESC")
                .expect("created_at DESC must lead the default order");
            let id_at = clause
                .find("m.id DESC")
                .expect("id DESC must be the stable tie-breaker");
            assert!(
                created_at_at < id_at,
                "created_at must sort before id: {clause}"
            );
            assert!(
                !clause.contains("rank_score")
                    && !clause.contains("display_name")
                    && !clause.contains("tenant_id"),
                "the admin default must not rank by score, name, or tenant: {clause}"
            );
            let limit_at = clause.find("LIMIT").expect("LIMIT follows ORDER BY");
            assert!(id_at < limit_at, "ORDER BY must precede LIMIT: {clause}");
        }
    }

    fn assert_latest_first_page_order(sql: &str) {
        let order_at = sql.find("ORDER BY").expect("ORDER BY clause");
        let clause = &sql[order_at..];
        assert!(
            clause.contains("m.created_at DESC") && clause.contains("m.id DESC"),
            "expected created_at DESC, id DESC default order: {clause}"
        );
        assert!(
            !clause.contains("rank_score")
                && !clause.contains("display_name")
                && !clause.contains("tenant_id"),
            "old rank/name/tenant ordering must be gone: {clause}"
        );
    }
}
