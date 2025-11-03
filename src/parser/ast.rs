use tree_sitter::Node;

pub fn estimate_complexity(node: &Node, source: &str) -> f64 {
    let mut walker = node.walk();
    let mut complexity = 1.0;
    for child in node.named_children(&mut walker) {
        match child.kind() {
            "if_statement" | "for_statement" | "while_statement" |
            "switch_statement" | "catch_clause" => complexity += 1.0,
            _ => {}
        }
    }
    complexity
}
