use tree_sitter::{Language, Parser, Node};
use std::path::Path;

use crate::metrics::compute_node_metrics_from_node;
use crate::types::{IRNode};

pub struct JsParser {}

impl JsParser {
    pub fn new() -> Self {
        Self { }
    }

    pub fn parse_file(&self, path: &str, source: &str, node_parent: &str, lang: Language) -> Vec<IRNode> {
        let mut out = Vec::new();

        let mut parser = Parser::new();
        parser
            .set_language(&lang)
            .expect("Failed to set language");
        let tree = match parser.parse(source, None) {
            Some(t) => t,
            None => return out,
        };
        let root = tree.root_node();

        // --- Collect metrics for this file ---
        let file_metrics = compute_node_metrics_from_node(&root, source);
        let mut cursor = root.walk();
        self.walk_node(&root, &mut cursor, source, path, &mut out);

        // Add a top-level module node for the file itself
        out.push(IRNode {
            id: Self::get_file_name(path),
            name: Self::get_file_name(path),
            kind: "module".to_string(),
            parent: Some(node_parent.to_string()),
            path: Some(path.to_string()),
            metrics: Some(file_metrics),
            emotion: None,
            style: None,
            tags: None,
            status: None,
            calls: None,
        });

        out
    }

    /// Recursively walk the AST and capture interesting nodes
    fn walk_node<'tree>(
        &self,
        node: &Node<'tree>,
        cursor: &mut tree_sitter::TreeCursor<'tree>,
        source: &str,
        path: &str,
        out: &mut Vec<IRNode>,
    ) {
        match node.kind() {
            "function_declaration" => {
                if let Some(ir) = self.handle_function_declaration(node, source, path) {
                    out.push(ir);
                }
            }
            "class_declaration" => {
                if let Some(ir) = self.handle_class_declaration(node, source, path) {
                    out.push(ir);
                }
            }
            "lexical_declaration" | "variable_declaration" => {
                let mut w = node.walk();
                for child in node.named_children(&mut w) {
                    if child.kind() == "variable_declarator" {
                        if let Some(ir) = self.handle_variable_declarator(&child, source, path) {
                            out.push(ir);
                        }
                    }
                }
            }
            _ => {}
        }

        for child in node.named_children(cursor) {
            let mut child_cursor = child.walk();
            self.walk_node(&child, &mut child_cursor, source, path, out);
        }
    }

    fn handle_function_declaration(&self, node: &Node, source: &str, path: &str) -> Option<IRNode> {
        let name = node
            .child_by_field_name("name")
            .and_then(|n| n.utf8_text(source.as_bytes()).ok())
            .unwrap_or("<anonymous>");

        let metrics = compute_node_metrics_from_node(node, source);

        Some(IRNode {
            id: format!("{}::fn", name),
            name: name.to_string(),
            kind: "function".to_string(),
            parent: Some(Self::get_file_name(path)),
            path: Some(path.to_string()),
            metrics: Some(metrics),
            emotion: None,
            style: None,
            tags: None,
            status: None,
            calls: None,
        })
    }
    
    fn handle_class_declaration(&self, node: &Node, source: &str, path: &str) -> Option<IRNode> {
        let name = node
            .child_by_field_name("name")
            .and_then(|n| n.utf8_text(source.as_bytes()).ok())
            .unwrap_or("<anonymous_class");

        let metrics = compute_node_metrics_from_node(node, source);

        Some(IRNode {
            id: format!("{}::class", name),
            name: name.to_string(),
            kind: "class".to_string(),
            parent: Some(Self::get_file_name(path)),
            path: Some(path.to_string()),
            metrics: Some(metrics),
            emotion: None,
            style: None,
            tags: None,
            status: None,
            calls: None,
        })
    }

    
    fn handle_variable_declarator(&self, node: &Node, source: &str, path: &str) -> Option<IRNode> {
        let name_node = node.child_by_field_name("name").or_else(|| node.child(0));
        let ident = name_node
            .and_then(|n| n.utf8_text(source.as_bytes()).ok())
            .unwrap_or("<unknown>");

        let init_node = node.child_by_field_name("value").or_else(|| node.child(1));

        if let Some(init) = init_node {
            match init.kind() {
                "arrow_function" | "function_expression" | "function" => {
                    if init.kind() == "arrow_function" && is_arrow_function_effectively_empty(&init) {
                        return None;
                    }

                    let metrics = compute_node_metrics_from_node(&init, source);

                    return Some(IRNode {
                        id: format!("{}::fnexpr", ident),
                        name: ident.to_string(),
                        kind: "function".to_string(),
                        parent: Some(Self::get_file_name(path)),
                        path: Some(path.to_string()),
                        metrics: Some(metrics),
                        emotion: None,
                        style: None,
                        tags: None,
                        status: None,
                        calls: None,
                    });
                }
                _ => {}
            }
        }
        None
    }

    fn get_file_name(path: &str) -> String {
        Path::new(path).file_name()
            .and_then(|os_str| os_str.to_str())
            .unwrap_or("")
            .to_string()
    }
}

fn is_arrow_function_effectively_empty(node: &Node) -> bool {
    if let Some(body) = node.named_child(node.named_child_count().saturating_sub(1)) {
        match body.kind() {
            "statement_block" | "block" | "parenthesized_expression" | "jsx_element" => {
                body.named_child_count() == 0
            }
            _ => false,
        }
    } else {
        false
    }
}
