use std::fs;
use std::path::Path;
use walkdir::WalkDir;

use crate::parser::js_parser::{JsParser};
use crate::types::{IRNode};
use anyhow::{Ok, Result};

pub mod ast;
pub mod js_parser;

pub fn parse_project(project_id: &str, root: &Path) -> Result<Vec<IRNode>> {
    let mut nodes: Vec<IRNode> = Vec::new();

    let js_parser = JsParser::new();
    // Walk all files recursively
    for entry in WalkDir::new(root) {
        let entry = entry?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let src = fs::read_to_string(path)?;
        // detect JS/TS file by extension
        let ext = path.extension().and_then(|s| s.to_str());
        let u_path = path.to_str().unwrap();
        match ext {
            Some("js") | Some("jsx") => {
                let f_n = js_parser.parse_file(u_path, &src, project_id, tree_sitter_javascript::LANGUAGE.into());
                nodes.extend(f_n);
            }
            Some("ts") => {
                let f_n = js_parser.parse_file(u_path, &src, project_id, tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into());
                nodes.extend(f_n);
            }
            Some("tsx") => {
                let f_n = js_parser.parse_file(u_path, &src, project_id, tree_sitter_typescript::LANGUAGE_TSX.into());
                nodes.extend(f_n);
            }
            Some(&_) | None => {}
        } 
    }

    Ok(nodes)
}

