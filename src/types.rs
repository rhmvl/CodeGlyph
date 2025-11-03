use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProjectMetrics {
    #[serde(rename = "totalFiles")]
    pub total_files: usize,
    #[serde(rename = "totalLOC")]
    pub total_loc: usize,
    #[serde(rename = "averageComplexity")]
    pub average_complexity: f64,
    #[serde(rename = "averageDepth")]
    pub average_depth: f64,
    pub dependencies: usize,
    pub functions: usize,
    pub classes: usize,
}

#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct VisualDefaults {
    #[serde(rename = "colorScale")]
    pub color_scale: String,
    #[serde(rename = "sizeScale")]
    pub size_scale: String,
    pub layout: String,
    pub theme: String,
}

#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct AnalysisSettings {
    #[serde(rename = "complexityThreshold")]
    pub complexity_threshold: usize,
    #[serde(rename = "ignorePatterns")]
    pub ignore_patterns: Vec<String>,
    #[serde(rename = "includeDocstrings")]
    pub include_docstrings: bool,
}

#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct ProjectConfig {
    #[serde(rename = "visualDefaults")]
    pub visual_defaults: VisualDefaults,
    #[serde(rename = "analysisSettings")]
    pub analysis_settings: AnalysisSettings,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub language: Vec<String>,
    pub version: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "lastScanned")]
    pub last_scanned: String,
    #[serde(rename = "sourcePath")]
    pub source_path: String,
    pub metrics: ProjectMetrics,
    pub config: ProjectConfig,
}

#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct NodeMetrics {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loc: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub complexity: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub imports: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub functions: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub classes: Option<usize>,

    #[serde(rename = "lastModified")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub methods: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub calls: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Style {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,

    #[serde(rename = "highlightColor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlight_color: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Emotion {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tension: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub stability: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub harmony: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IRNode {
    pub id: String,
    pub name: String,

    #[serde(rename = "type")]
    pub kind: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<NodeMetrics>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub emotion: Option<Emotion>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub calls: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Link {
    pub source: String,
    pub target: String,
    pub relation: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MetadataEngine {
    #[serde(rename = "languageSupport")]
    pub language_support: Vec<String>,
    #[serde(rename = "analysisTimeMs")]
    pub analysis_time_ms: u128,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Metadata {
    pub generator: String,
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    #[serde(rename = "exportedAt")]
    pub exported_at: String,
    pub engine: MetadataEngine,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Output {
    pub project: Project,
    pub nodes: Vec<IRNode>,
    pub links: Vec<Link>,
    pub metadata: Metadata,
}
