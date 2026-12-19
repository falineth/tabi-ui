//! Markdown parsing independent of Dioxus. For a complete document view,
//! use [`Markdown`](crate::components::Markdown).

pub mod blocks;
mod span;

use std::ops::Range;

pub use blocks::MarkdownBlock;
pub use span::{SpanPart, process_markdown_span};

/// A block and its zero-based, end-exclusive line range in the input.
/// Ranges include syntax lines such as fences, underlines and table separators.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedBlock {
    pub lines: Range<usize>,
    pub block: MarkdownBlock,
}

/// Parse one level of Markdown. Consecutive ordered items remain separate.
/// Quotes and list continuations contain Markdown that can be parsed recursively.
/// An empty input or a trailing newline contributes an editable blank line.
pub fn parse_markdown(markdown: &str) -> Vec<ParsedBlock> {
    let mut lines: Vec<_> = markdown.split('\n').rev().map(String::from).collect();
    let count = lines.len();
    let mut blocks = Vec::new();
    let mut start = 0;
    while let Some(line) = lines.pop() {
        let block = blocks::read_next_block(line, &mut lines);
        let end = count - lines.len();
        blocks.push(ParsedBlock {
            lines: start..end,
            block,
        });
        start = end;
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_syntax_lines_and_trailing_blank() {
        let blocks = parse_markdown("Title\n===\n|a|b|\n|:-|--|\n|1|2|\n```md\n# literal\n```\n");
        assert_eq!(
            blocks.iter().map(|b| b.lines.clone()).collect::<Vec<_>>(),
            [0..2, 2..5, 5..8, 8..9]
        );
        assert!(matches!(blocks[0].block, MarkdownBlock::Heading(1, _)));
        assert!(matches!(blocks[1].block, MarkdownBlock::Table(_, _)));
        assert_eq!(
            blocks[2].block,
            MarkdownBlock::CodeBlock(Some("md".into()), vec!["# literal".into()])
        );
        assert_eq!(blocks[3].block, MarkdownBlock::BlankLine());
        assert_eq!(parse_markdown("")[0].lines, 0..1);
    }

    #[test]
    fn extracts_only_the_language_and_preserves_literal_code() {
        let blocks = parse_markdown("  ```c++\n  int x;\n```\n```\nopen");
        assert_eq!(
            blocks[0].block,
            MarkdownBlock::CodeBlock(Some("c++".into()), vec!["  int x;".into()])
        );
        assert_eq!(
            blocks[1].block,
            MarkdownBlock::CodeBlock(None, vec!["open".into()])
        );
    }

    #[test]
    fn preserves_item_boundaries_and_nested_blank_lines() {
        let blocks =
            parse_markdown("1) first\n\n  - child\n2. second\n> hello\n> world\n```\nopen");
        assert_eq!(blocks[0].lines, 0..3);
        assert_eq!(
            blocks[0].block,
            MarkdownBlock::OrderedListItem("first".into(), "\n - child".into())
        );
        assert_eq!(blocks[1].lines, 3..4);
        assert_eq!(blocks[2].lines, 4..6);
        assert_eq!(blocks[3].lines, 6..8);
    }
}
