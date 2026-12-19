use std::fmt::Display;

#[derive(Debug, Clone, PartialEq, Default)]
pub enum TableAlignment {
    Left,
    Center,
    #[default]
    Right,
}

impl Display for TableAlignment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Left => "left".fmt(f),
            Self::Center => "center".fmt(f),
            Self::Right => "right".fmt(f),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MarkdownBlock {
    Heading(u8, String),
    BlankLine(),
    HorizontalRule(),
    CheckBox(bool, String),
    UnorderedListItem(String, String),
    OrderedListItem(String, String),
    BlockQuote(String),
    Paragraph(String),
    Table(Vec<TableAlignment>, Vec<Vec<String>>),
    CodeBlock(Option<String>, Vec<String>),
}

pub fn read_next_block(line: String, lines: &mut Vec<String>) -> MarkdownBlock {
    as_blank_line(line)
        .or_else(as_checkbox)
        .or_else(|line| as_unordered_list(line, lines))
        .or_else(|line| as_heading_block(line, lines))
        .or_else(|line| as_table_block(line, lines))
        .or_else(as_horizontal_rule)
        .or_else(|line| as_blockquote(line, lines))
        .or_else(|line| as_ordered_list(line, lines))
        .or_else(|line| as_codeblock(line, lines))
        .unwrap_or_else(MarkdownBlock::Paragraph)
}

fn as_blank_line(line: String) -> Result<MarkdownBlock, String> {
    if line.is_empty() {
        return Ok(MarkdownBlock::BlankLine());
    }

    Err(line)
}

fn as_heading_block(line: String, lines: &mut Vec<String>) -> Result<MarkdownBlock, String> {
    if let Some(heading_text) = line.strip_prefix("# ") {
        return Ok(MarkdownBlock::Heading(1, heading_text.trim().to_string()));
    }

    if let Some(heading_text) = line.strip_prefix("## ") {
        return Ok(MarkdownBlock::Heading(2, heading_text.trim().to_string()));
    }

    if let Some(heading_text) = line.strip_prefix("### ") {
        return Ok(MarkdownBlock::Heading(3, heading_text.trim().to_string()));
    }

    if let Some(heading_text) = line.strip_prefix("#### ") {
        return Ok(MarkdownBlock::Heading(4, heading_text.trim().to_string()));
    }

    if let Some(heading_text) = line.strip_prefix("##### ") {
        return Ok(MarkdownBlock::Heading(5, heading_text.trim().to_string()));
    }

    if let Some(heading_text) = line.strip_prefix("###### ") {
        return Ok(MarkdownBlock::Heading(6, heading_text.trim().to_string()));
    }

    if let Some(next_line) = lines.pop() {
        if !next_line.is_empty() && next_line.as_bytes().iter().all(|&byte| byte == b'=') {
            return Ok(MarkdownBlock::Heading(1, line));
        }

        if !next_line.is_empty() && next_line.as_bytes().iter().all(|&byte| byte == b'-') {
            return Ok(MarkdownBlock::Heading(2, line));
        }

        lines.push(next_line);
    }

    Err(line)
}

fn as_table_block(line: String, lines: &mut Vec<String>) -> Result<MarkdownBlock, String> {
    if !line.starts_with("|") || !line.ends_with("|") {
        return Err(line);
    }

    let pipe_count = line.as_bytes().iter().filter(|&&c| c == b'|').count();

    if pipe_count < 3 {
        return Err(line);
    }

    let row = line
        .split("|")
        .skip(1)
        .take(pipe_count - 1)
        .map(|cell| cell.to_string())
        .collect::<Vec<_>>();

    let column_count = row.len();

    let Some(header_marker_line) = lines.pop() else {
        return Err(line);
    };

    if !header_marker_line.starts_with("|") || !header_marker_line.ends_with("|") {
        lines.push(header_marker_line);
        return Err(line);
    }

    if header_marker_line
        .as_bytes()
        .iter()
        .filter(|&&c| c == b'|')
        .count()
        != column_count + 1
    {
        lines.push(header_marker_line);
        return Err(line);
    }

    let alignment = header_marker_line
        .split("|")
        .skip(1)
        .take(column_count)
        .map(|cell| {
            let bytes = cell.trim().as_bytes();

            let start = *bytes.first()?;

            let end = *bytes.last()?;

            if !bytes.iter().all(|&byte| matches!(byte, b'-' | b':')) {
                return None;
            }

            if start == b':' && end == b':' {
                return Some(TableAlignment::Center);
            }

            if end == b':' {
                return Some(TableAlignment::Right);
            }

            return Some(TableAlignment::Left);
        })
        .collect::<Option<Vec<_>>>();

    let Some(alignment) = alignment else {
        lines.push(header_marker_line);
        return Err(line);
    };

    let mut table_rows: Vec<Vec<String>> = Vec::default();
    table_rows.push(row);

    while let Some(next_line) = lines.pop() {
        if !next_line.starts_with("|") || !next_line.ends_with("|") {
            lines.push(next_line);
            return Ok(MarkdownBlock::Table(alignment, table_rows));
        }

        if next_line.as_bytes().iter().filter(|&&c| c == b'|').count() != column_count + 1 {
            lines.push(next_line);
            return Ok(MarkdownBlock::Table(alignment, table_rows));
        }

        let next_row = next_line
            .split("|")
            .skip(1)
            .take(column_count)
            .map(|cell| cell.to_string())
            .collect::<Vec<_>>();
        table_rows.push(next_row);
    }

    Ok(MarkdownBlock::Table(alignment, table_rows))
}

fn as_horizontal_rule(line: String) -> Result<MarkdownBlock, String> {
    if line.len() > 2
        && (line.as_bytes().iter().all(|&byte| byte == b'-')
            || line.as_bytes().iter().all(|&byte| byte == b'*'))
    {
        return Ok(MarkdownBlock::HorizontalRule());
    }

    Err(line)
}

fn as_checkbox(line: String) -> Result<MarkdownBlock, String> {
    let no_indenting = line.trim_start();

    if no_indenting == "- [ ]" {
        return Ok(MarkdownBlock::CheckBox(false, String::default()));
    }

    if let Some(text) = no_indenting.strip_prefix("- [ ] ") {
        return Ok(MarkdownBlock::CheckBox(false, text.to_string()));
    }

    if matches!(no_indenting, "- [x]" | "- [X]") {
        return Ok(MarkdownBlock::CheckBox(true, String::default()));
    }

    if let Some(text) = no_indenting.strip_prefix("- [x] ") {
        return Ok(MarkdownBlock::CheckBox(true, text.to_string()));
    }

    if let Some(text) = no_indenting.strip_prefix("- [X] ") {
        return Ok(MarkdownBlock::CheckBox(true, text.to_string()));
    }

    return Err(line);
}

fn as_unordered_list(line: String, lines: &mut Vec<String>) -> Result<MarkdownBlock, String> {
    let no_indenting = line.trim_start();

    if no_indenting == "-" {
        return Ok(MarkdownBlock::UnorderedListItem(
            String::default(),
            String::default(),
        ));
    }

    if let Some(text) = no_indenting
        .strip_prefix("- ")
        .or_else(|| no_indenting.strip_prefix("* "))
    {
        let mut nested_lines = Vec::new();

        let indent_level = line.len() - text.len();

        while let Some(next_line) = lines.pop() {
            let next_line_start = next_line
                .as_bytes()
                .iter()
                .take(indent_level)
                .cloned()
                .collect::<Vec<_>>();

            if next_line_start.len() != indent_level
                || !next_line_start.iter().all(u8::is_ascii_whitespace)
            {
                lines.push(next_line);
                break;
            }

            let Ok(next_line_start) = std::str::from_utf8(&next_line_start) else {
                lines.push(next_line);
                break;
            };

            let Some(next_line_content) = next_line.strip_prefix(next_line_start) else {
                lines.push(next_line);
                break;
            };

            nested_lines.push(next_line_content.to_string());
        }

        return Ok(MarkdownBlock::UnorderedListItem(
            text.to_string(),
            nested_lines.join("\n"),
        ));
    }

    Err(line)
}

fn as_ordered_list(line: String, lines: &mut Vec<String>) -> Result<MarkdownBlock, String> {
    let no_indenting = line.trim_start();

    let content_indenting_level = 1 + line.len() - no_indenting.len();

    let mut byte_iter = no_indenting.as_bytes().iter().copied();

    while let Some(byte) = byte_iter.next() {
        if byte.is_ascii_digit() {
            continue;
        }

        if (byte == b'.' || byte == b')') && byte_iter.next() == Some(b' ') {
            let remaining_bytes = byte_iter.collect::<Vec<_>>();

            if let Ok(remaining_text) = String::from_utf8(remaining_bytes) {
                let mut nested_lines = Vec::new();

                while let Some(next_line) = lines.pop() {
                    if next_line.as_bytes().iter().all(u8::is_ascii_whitespace) {
                        nested_lines.push(next_line);
                        continue;
                    }

                    let next_line_start = next_line
                        .as_bytes()
                        .iter()
                        .take(content_indenting_level)
                        .cloned()
                        .collect::<Vec<_>>();

                    if next_line_start.len() != content_indenting_level
                        || !next_line_start.iter().all(u8::is_ascii_whitespace)
                    {
                        lines.push(next_line);
                        break;
                    }

                    let Ok(next_line_start) = std::str::from_utf8(&next_line_start) else {
                        lines.push(next_line);
                        break;
                    };

                    let Some(next_line_content) = next_line.strip_prefix(next_line_start) else {
                        lines.push(next_line);
                        break;
                    };

                    nested_lines.push(next_line_content.to_string());
                }

                return Ok(MarkdownBlock::OrderedListItem(
                    remaining_text,
                    nested_lines.join("\n"),
                ));
            }
        }

        break;
    }

    Err(line)
}

fn as_blockquote(line: String, lines: &mut Vec<String>) -> Result<MarkdownBlock, String> {
    let Some(text) = line.strip_prefix("> ") else {
        return Err(line);
    };

    let mut quote_lines = vec![text.to_string()];

    while let Some(next_line) = lines.pop() {
        let Some(next_quote_line) = next_line.strip_prefix("> ") else {
            lines.push(next_line);
            break;
        };

        quote_lines.push(next_quote_line.to_string());
    }

    Ok(MarkdownBlock::BlockQuote(quote_lines.join("\n")))
}

fn as_codeblock(line: String, lines: &mut Vec<String>) -> Result<MarkdownBlock, String> {
    let Some(info) = line.trim_start().strip_prefix("```") else {
        return Err(line);
    };

    let language = match info.trim_start_matches('`') {
        "" => None,
        text => Some(text.to_string()),
    };

    let mut code_lines: Vec<String> = Vec::default();

    while let Some(next_line) = lines.pop() {
        if next_line.trim_start().starts_with("```") {
            break;
        }

        code_lines.push(next_line);
    }

    Ok(MarkdownBlock::CodeBlock(language, code_lines))
}
