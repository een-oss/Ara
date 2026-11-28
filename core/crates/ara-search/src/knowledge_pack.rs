//! Knowledge packs: curated offline documents a buyer installs from the
//! store (e.g. مكتبة القانون المصري). A pack is licensed, sealed and
//! installed through the same add-on flow as role packs; its documents
//! join the local index with source-prefixed names so every citation
//! shows the pack as its origin. Content is owner-curated: the pack JSON
//! carries the text plus its stated source for each document.

use ara_core_api::{AraError, AraResult};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq)]
pub struct KnowledgeDoc {
    pub name: String,
    /// Where the curator took the text from (law number/gazette issue,
    /// URL, edition). Surfaced to the user - honesty about provenance.
    pub source: String,
    pub text: String,
}

/// Parses an installed knowledge pack (`addons/<id>.json`, kind
/// `"knowledge"`). Returns one entry per document, validated.
pub fn parse_knowledge_pack(json: &str) -> AraResult<(String, Vec<KnowledgeDoc>)> {
    #[derive(Deserialize)]
    struct Pack {
        schema_version: u32,
        kind: String,
        id: String,
        version: u32,
        name_ar: String,
        documents: Vec<Doc>,
    }
    #[derive(Deserialize)]
    struct Doc {
        name: String,
        source: String,
        text: String,
    }
    let pack: Pack = serde_json::from_str(json)
        .map_err(|e| AraError::InvalidInput(format!("knowledge pack: invalid json: {e}")))?;
    if pack.schema_version != 1 {
        return Err(AraError::InvalidInput(format!(
            "knowledge pack '{}': unsupported schema_version {}",
            pack.id, pack.schema_version
        )));
    }
    if pack.kind != "knowledge" {
        return Err(AraError::InvalidInput(format!(
            "knowledge pack '{}': kind must be knowledge",
            pack.id
        )));
    }
    if pack.version == 0 || pack.documents.is_empty() {
        return Err(AraError::InvalidInput(format!(
            "knowledge pack '{}': version must be >= 1 and documents non-empty",
            pack.id
        )));
    }
    let mut docs = Vec::with_capacity(pack.documents.len());
    for d in pack.documents {
        if d.name.trim().is_empty() || d.source.trim().is_empty() || d.text.trim().is_empty() {
            return Err(AraError::InvalidInput(format!(
                "knowledge pack '{}': every document needs name, source and text",
                pack.id
            )));
        }
        if d.text.len() > crate::MAX_FILE_BYTES {
            return Err(AraError::InvalidInput(format!(
                "knowledge pack '{}': document '{}' too large",
                pack.id, d.name
            )));
        }
        docs.push(KnowledgeDoc { name: d.name, source: d.source, text: d.text });
    }
    Ok((pack.name_ar, docs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_validates() {
        let good = r#"{"schema_version":1,"kind":"knowledge","id":"k1","version":1,
            "name_ar":"مكتبة","documents":[{"name":"مادة 1","source":"مصدر","text":"نص"}]}"#;
        let (name, docs) = parse_knowledge_pack(good).unwrap();
        assert_eq!(name, "مكتبة");
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].source, "مصدر");
        assert!(parse_knowledge_pack(&good.replace("\"knowledge\"", "\"roles\"")).is_err());
        assert!(parse_knowledge_pack(&good.replace("\"schema_version\":1", "\"schema_version\":9")).is_err());
        assert!(parse_knowledge_pack(&good.replace("\"source\":\"مصدر\"", "\"source\":\"\"")).is_err());
        assert!(parse_knowledge_pack("not json").is_err());
    }

    #[test]
    fn shipped_law_pack_template_parses() {
        let (name, docs) =
            parse_knowledge_pack(include_str!("../../../../addons/packs/knowledge-law-eg.json"))
                .expect("template parses");
        assert!(!name.is_empty());
        assert!(!docs.is_empty());
    }
}
