use clap::Args;
use std::path::{PathBuf};

use crate::parser::parse_project;
use crate::metrics::{compute_links, compute_project_metrics};
use crate::exporter::json::{file_json_export};
use crate::types::{Metadata, Output, Project};

#[derive(Args)]
pub struct AnalyzeCmd {
    #[arg(short, long, value_name = "PATH")]
    pub path: PathBuf,
    #[arg(short, long, default_value = "output.json")]
    pub out: PathBuf,
    #[arg(long, default_value = "project")]
    pub name: String,
}

impl AnalyzeCmd {
    pub fn run(&self) -> anyhow::Result<()> {
        let path = &self.path;
        let name = &self.name;

        if !path.exists() {
            anyhow::bail!("Path does not exist: {}", path.display());
        }

        println!("Analyzing {} ...", path.display());

        // Parse source(s)
        // TODO: Get the project name or id from a config file (ex: package.json, Cargo.toml)
        let project_id = name;
        let nodes = parse_project(project_id, path)?;
        let links = compute_links(&nodes);
        let metrics = compute_project_metrics(&nodes);

        let project = Project { 
            id: project_id.to_string(),
            name: name.to_string(),
            language: vec!["typescript".into(), "javascript".into()],
            created_at: chrono::Utc::now().to_rfc3339(),
            last_scanned: chrono::Utc::now().to_rfc3339(),
            version: "1.1.0".into(),
            source_path: path.to_string_lossy().to_string(),
            metrics,
            config: Default::default(),
        };

        let export = Output {
            project,
            nodes,
            links,
            metadata: Metadata::new(0),
        };

        // Export to JSON
        file_json_export(&export, self.out.clone())?;

        println!("Analysis complete → {}", self.out.display());
        Ok(())
    }
}
