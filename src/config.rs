use chrono::Utc;

use crate::types::{Metadata, MetadataEngine};

impl Metadata {
    pub fn new(analysis_time_ms: u128) -> Self {
        Metadata {
            generator: "CodeGlyph Analyzer v1.0".to_string(),
            schema_version: "1.1".to_string(),
            exported_at: Utc::now().to_rfc3339(),
            engine: MetadataEngine {
                language_support: vec![
                    "js","jsx","ts","tsx"
                ].into_iter().map(|s| s.to_string()).collect(),
                analysis_time_ms,
            },
        }
    }
}
