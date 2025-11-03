use chrono::{DateTime, Utc};
use std::fs;
use std::path::Path;
use std::time::SystemTime;
use tree_sitter::Node;

use crate::types::{IRNode, Link, NodeMetrics, ProjectMetrics};

/// Estimate complexity for a given AST node subtree.
/// Baseline complexity = 1.0. Each branching/decision node adds +1.0.
///
/// Decision nodes considered: if_statement, for_statement, while_statement,
/// do_statement, switch_statement, conditional_expression, catch_clause, ternary_expression
pub fn estimate_complexity<'tree>(node: &Node<'tree>, _source: &str) -> f64 {
    let mut complexity = 1.0_f64;

    let mut stack = vec![node.clone()];

    while let Some(current) = stack.pop() {
        // examine kind
        match current.kind() {
            "if_statement"
            | "for_statement"
            | "for_in_statement"
            | "for_of_statement"
            | "while_statement"
            | "do_statement"
            | "switch_statement"
            | "catch_clause"
            | "conditional_expression"
            | "ternary_expression"
            | "logical_expression" // && || can add branchiness
            => {
                complexity += 1.0;
            }
            _ => {}
        }

        // push named children
        let mut child_cursor = current.walk();
        for child in current.named_children(&mut child_cursor) {
            stack.push(child);
        }
    }

    complexity
}

/// Count import-style statements in a tree rooted at `node`.
/// Looks for: import_declaration, import_statement, require call expressions.
/// Returns count as usize (0 if none).
pub fn count_imports<'tree>(node: &Node<'tree>, source: &str) -> usize {
    let mut count = 0usize;
    let mut stack = vec![node.clone()];

    while let Some(current) = stack.pop() {
        match current.kind() {
            "import_statement" | "import_declaration" | "export_statement" => {
                count += 1;
            }
            "call_expression" => {
                // check for require(...) pattern
                if let Some(fn_node) = current.child_by_field_name("function") {
                    if let Ok(text) = fn_node.utf8_text(source.as_bytes()) {
                        if text == "require" {
                            count += 1;
                        }
                    }
                } else if current.child(0).is_some() {
                    if let Ok(text) = current.child(0).unwrap().utf8_text(source.as_bytes()) {
                        if text == "require" {
                            count += 1;
                        }
                    }
                }
            }
            _ => {}
        }

        let mut cursor = current.walk();
        for child in current.named_children(&mut cursor) {
            stack.push(child);
        }
    }

    count
}

/// Count function, class, method declarations and call expressions within a subtree.
/// Returns (functions, classes, methods, calls) as usize tuples.
pub fn count_functions_classes_methods_calls<'tree>(
    node: &Node<'tree>,
    _source: &str,
) -> (usize, usize, usize, usize) {
    let mut functions = 0;
    let mut classes = 0;
    let mut methods = 0;
    let mut calls = 0;

    let mut stack = vec![node.clone()];

    while let Some(current) = stack.pop() {
        match current.kind() {
            "function_declaration" | "function" | "function_expression" | "arrow_function" => {
                // arrow_functions assigned to variables still count as functions
                functions += 1;
            }
            "class_declaration" | "class" => {
                classes += 1;
            }
            "method_definition" | "method" | "property_definition" => {
                methods += 1;
            }
            "call_expression" => {
                calls += 1;
            }
            _ => {}
        }

        let mut child_cursor = current.walk();
        for child in current.named_children(&mut child_cursor) {
            stack.push(child);
        }
    }

    (functions, classes, methods, calls)
}

/// Get file last modified timestamp in RFC3339 format if available.
pub fn last_modified_from_path(path: &Path) -> Option<String> {
    if let Ok(meta) = fs::metadata(path) {
        if let Ok(mtime) = meta.modified() {
            // Convert SystemTime -> DateTime<Utc>
            let dt: DateTime<Utc> = match DateTime::<Utc>::from(mtime) {
                dt => dt,
            };
            return Some(dt.to_rfc3339());
        }
    }
    None
}

/// Build a NodeMetrics from a Tree-sitter node subtree and an optional file path.
/// This function fills: loc, complexity, imports, functions, classes, methods, calls, last_modified.
/// If values are zero or unavailable, fields will be `None` except `complexity` which has baseline 1.0.
pub fn compute_node_metrics_from_node<'tree>(
    node: &Node<'tree>,
    source: &str,
) -> NodeMetrics {
    // LOC
    let loc = {
        let start_row = node.start_position().row;
        let end_row = node.end_position().row;
        let lines = (end_row as isize - start_row as isize + 1).max(0) as usize;
        if lines == 0 { None } else { Some(lines) }
    };

    // complexity (always at least 1.0)
    let complexity = {
        let est = estimate_complexity(node, source);
        Some(if est < 1.0 { 1.0 } else { est })
    };

    // imports
    let imports_count = count_imports(node, source);
    let imports = if imports_count > 0 { Some(imports_count) } else { None };

    // functions/classes/methods/calls
    let (functions, classes, methods, calls) = count_functions_classes_methods_calls(node, source);
    let functions = if functions > 0 { Some(functions) } else { None };
    let classes = if classes > 0 { Some(classes) } else { None };
    let methods = if methods > 0 { Some(methods) } else { None };
    let calls = if calls > 0 { Some(calls) } else { None };

    // last modified
    let last_modified = last_modified_from_path(Path::new(source));

    NodeMetrics {
        loc,
        complexity,
        imports,
        functions,
        classes,
        methods,
        calls,
        last_modified,
    }
}

/// Aggregate project-level metrics from a list of IRNodes.
/// This fills ProjectMetrics with totals and averages. If there are no relevant nodes,
/// averages are set to 0.0 to avoid NaN.
pub fn compute_project_metrics(nodes: &[IRNode]) -> ProjectMetrics {
    let total_files = nodes.iter().filter(|n| n.kind == "module" || n.parent.as_deref() == Some("project")).count();
    let total_loc: usize = nodes
        .iter()
        .filter_map(|n| n.metrics.as_ref().and_then(|m| m.loc))
        .sum();

    let (sum_complexity, complexity_count): (f64, usize) = nodes
        .iter()
        .filter_map(|n| n.metrics.as_ref().and_then(|m| m.complexity))
        .fold((0.0, 0usize), |(acc, cnt), c| (acc + c, cnt + 1));

    let average_complexity = if complexity_count > 0 {
        sum_complexity / complexity_count as f64
    } else {
        1.0 // default baseline
    };

    // naive average depth = not yet computed; set to 0.0 or compute separately
    let average_depth = 0.0;

    // dependencies = sum of imports across nodes (if any)
    let dependencies: usize = nodes
        .iter()
        .filter_map(|n| n.metrics.as_ref().and_then(|m| m.imports))
        .sum();

    let functions = nodes.iter().filter(|n| n.kind == "function").count();
    let classes = nodes.iter().filter(|n| n.kind == "class").count();

    ProjectMetrics {
        total_files,
        total_loc,
        average_complexity,
        average_depth,
        dependencies,
        functions,
        classes,
    }
}

/// Build graph links (contains, calls, imports) for the project.
/// 
/// - `contains`: parent → child (for hierarchy)
/// - `calls`: caller → callee (for function/method calls)
/// - `imports`: module → imported module/file (based on node.metrics.imports or node.calls if imported)
///
/// Returns: Vec<Link>
pub fn compute_links(nodes: &[IRNode]) -> Vec<Link> {
    let mut links = Vec::new();

    // 1. Contains links (hierarchy)
    for node in nodes.iter() {
        if let Some(parent) = &node.parent {
            links.push(Link {
                source: parent.clone(),
                target: node.id.clone(),
                relation: "contains".into(),
            });
        }
    }

    // 2. Calls links (function/method call relationships)
    for node in nodes.iter() {
        if let Some(calls) = &node.calls {
            for callee in calls {
                // only create link if target exists
                let exists = nodes.iter().any(|n| n.id == *callee);
                if exists {
                    links.push(Link {
                        source: node.id.clone(),
                        target: callee.clone(),
                        relation: "calls".into(),
                    });
                }
            }
        }
    }

    // 3. Imports links (module dependencies)
    // If a module node has imports (count > 0), we can guess dependencies by "tags" or "path"
    // Optionally, parse IRNode.tags or a `node.imports: Vec<String>` field if present.
    // for node in nodes.iter().filter(|n| n.kind == "module") {
    //     if let Some(imports) = &node.imports {
    //         for imported_path in imports {
    //             // Try to find target node by path or id match
    //             if let Some(target) = nodes.iter().find(|n| {
    //                 n.path.as_deref() == Some(imported_path.as_str()) || n.id == *imported_path
    //             }) {
    //                 links.push(Link {
    //                     source: node.id.clone(),
    //                     target: target.id.clone(),
    //                     relation: "imports".into(),
    //                 });
    //             }
    //         }
    //     }
    // }

    links
}
