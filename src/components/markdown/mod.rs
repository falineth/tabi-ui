mod heading;
mod span;
mod table;

use dioxus::prelude::*;
use dioxus_free_icons::Icon;
use dioxus_free_icons::icons::md_action_icons::MdCode;
use dioxus_free_icons::icons::md_toggle_icons::{MdCheckBox, MdCheckBoxOutlineBlank};
pub use heading::*;
pub use span::*;
pub use table::*;

use crate::markdown::{MarkdownBlock, ParsedBlock, parse_markdown};

#[component]
pub fn MarkdownCodeBlock(language: Option<String>, code: String) -> Element {
    rsx! {
        div { class: "markdown-code rounded-sm p-2 bg-view-foregroundnormal/10",
            div { class: "markdown-code-header flex items-center gap-2 text-sm text-view-foregroundinactive",
                Icon { icon: MdCode }
                if let Some(language) = language {
                    span { "{language}" }
                }
            }
            pre { class: "overflow-x-auto",
                code { "{code}" }
            }
        }
    }
}

#[component]
pub fn Markdown(
    #[props(default)] markdown: ReadSignal<String>,
    #[props(default)] class: String,
) -> Element {
    let text = markdown.read();

    if text.is_empty() {
        return rsx! {};
    }

    rsx! { div { class, {render_document(&text, 0)} } }
}

fn render_document(text: &str, depth: usize) -> Element {
    if depth >= 32 {
        return rsx! { "{text}" };
    }

    let blocks = parse_markdown(text);

    rsx! {
        for group in blocks.chunk_by(same_list) {
            {render_group(group, depth)}
        }
    }
}

fn same_list(a: &ParsedBlock, b: &ParsedBlock) -> bool {
    use MarkdownBlock::*;

    matches!(
        (&a.block, &b.block),
        (OrderedListItem(..), OrderedListItem(..)) | (UnorderedListItem(..), UnorderedListItem(..))
    )
}

fn render_group(group: &[ParsedBlock], depth: usize) -> Element {
    use MarkdownBlock::*;

    match &group[0].block {
        BlankLine() => rsx! { br {} },
        HorizontalRule() => rsx! { hr { class: "border-view-foregroundnormal/20" } },
        Heading(level, text) => rsx! { HeadingBlock { level: *level, text: text.clone() } },
        Paragraph(text) => rsx! { p { MarkdownSpan { text: text.clone() } } },
        BlockQuote(content) => rsx! {
            blockquote { class: "border-l-4 border-view-foregroundnormal/20 pl-4",
                {render_document(content, depth + 1)}
            }
        },
        Table(alignment, table) => {
            rsx! { TableBlock { table: table.clone(),alignment: alignment.clone() } }
        }
        CodeBlock(language, lines) => rsx! {
            MarkdownCodeBlock { language: language.clone(), code: lines.join("\n") }
        },
        CheckBox(checked, text, nested) => rsx! {
            p {
                if *checked {
                    Icon {
                        class: "inline-block mr-1",
                        icon: MdCheckBox
                    }
                } else {
                    Icon {
                        class: "inline-block mr-1",
                        icon: MdCheckBoxOutlineBlank
                    }
                }
                MarkdownSpan { text: text.clone() }
            }
            if !nested.is_empty() {
                div { class: "pl-5", {render_document(nested, depth + 1)} }
            }
        },
        OrderedListItem(..) => rsx! {
            ol { class: "list-decimal list-outside pl-5", {list_items(group, depth)} }
        },
        UnorderedListItem(..) => rsx! {
            ul { class: "list-disc list-outside pl-5", {list_items(group, depth)} }
        },
    }
}

fn list_items(items: &[ParsedBlock], depth: usize) -> Element {
    use MarkdownBlock::*;

    rsx! {
        for item in items {
            if let OrderedListItem(text, nested) | UnorderedListItem(text, nested) = &item.block {
                li {
                    MarkdownSpan { text: text.clone() }
                    if !nested.is_empty() {
                        {render_document(nested, depth + 1)}
                    }
                }
            }
        }
    }
}
