//! Insertion-only formatting of selected adjacent Rust declarations.

use tree_sitter::{Node, Parser};

/// Return formatted source, or reject a source file containing parse errors.
pub fn format(source: &str) -> Result<String, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|err| err.to_string())?;

    let tree = parser.parse(source, None).ok_or("Parsing cancelled")?;
    if tree.root_node().has_error() {
        return Err("Rust syntax tree contains errors; source left unchanged".into());
    }

    let mut edits = Vec::new();
    collect(tree.root_node(), source, &mut edits);
    edits.sort_unstable_by_key(|edit| edit.0);
    edits.dedup();

    let mut output = source.to_owned();
    for (offset, text) in edits.into_iter().rev() {
        output.insert_str(offset, &text);
    }

    Ok(output)
}

fn is_function(node: Node<'_>) -> bool {
    matches!(node.kind(), "function_item" | "function_signature_item")
}

fn is_tracked(node: Node<'_>) -> bool {
    is_function(node) || matches!(node.kind(), "struct_item" | "enum_item" | "impl_item")
}

fn needs_blank_line(previous: Node<'_>, next: Node<'_>) -> bool {
    (is_function(previous) && is_function(next))
        || matches!(
            (previous.kind(), next.kind()),
            (
                "function_item" | "struct_item" | "enum_item" | "impl_item",
                "impl_item"
            ) | ("impl_item" | "enum_item", "enum_item")
        )
}

fn collect(node: Node<'_>, source: &str, edits: &mut Vec<(usize, String)>) {
    let mut cursor = node.walk();
    let mut previous = None;
    let mut prefix = None;
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            "line_comment" | "block_comment" => {
                if let Some((item, end)) = previous {
                    if prefix.is_none() && !source[end..child.start_byte()].contains('\n') {
                        // A trailing comment belongs to the preceding declaration.
                        previous = Some((item, trim_end(source, child.end_byte())));
                    } else {
                        prefix.get_or_insert(child.start_byte());
                    }
                }
            }
            "attribute_item" => {
                prefix.get_or_insert(child.start_byte());
            }
            _ if is_tracked(child) => {
                if let Some((item, end)) = previous {
                    let start = prefix.unwrap_or(child.start_byte());
                    let gap = &source[end..start];
                    if needs_blank_line(item, child) && gap.chars().all(char::is_whitespace) {
                        let count = gap.bytes().filter(|&b| b == b'\n').count();
                        let missing = 2_usize.saturating_sub(count);
                        if missing > 0 {
                            let newline = if gap.contains("\r\n")
                                || (!gap.contains('\n') && source.contains("\r\n"))
                            {
                                "\r\n"
                            } else {
                                "\n"
                            };
                            // Insert before the existing line ending, retaining indentation.
                            let offset = gap.find('\n').map_or(end, |i| {
                                end + if i > 0 && gap.as_bytes()[i - 1] == b'\r' {
                                    i - 1
                                } else {
                                    i
                                }
                            });
                            edits.push((offset, newline.repeat(missing)));
                        }
                    }
                }
                previous = Some((child, child.end_byte()));
                prefix = None;
            }
            _ => {
                previous = None;
                prefix = None;
            }
        }
        collect(child, source, edits);
    }
}

fn trim_end(source: &str, end: usize) -> usize {
    source[..end].trim_end_matches(['\r', '\n']).len()
}
