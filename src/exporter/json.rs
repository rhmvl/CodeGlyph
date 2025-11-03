use std::path::{PathBuf};
use std::fs;
use serde_json::to_string_pretty;

use crate::types::Output;

pub fn json_export(export: &Output) -> String {
    to_string_pretty(export).unwrap()
}

pub fn file_json_export(export: &Output, output_path: PathBuf) -> std::io::Result<()> { 
    fs::write(output_path, json_export(export))
}
