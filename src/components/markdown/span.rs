use dioxus::prelude::*;

use crate::markdown::{SpanPart, process_markdown_span};

#[component]
pub fn MarkdownSpan(text: String) -> Element {
    render_parts(&process_markdown_span(&text))
}

fn render_parts(parts: &[SpanPart]) -> Element {
    rsx! {
        for part in parts {
            match part {
                SpanPart::Text(text) => rsx! { "{text}" },
                SpanPart::Italic(parts) => rsx! {
                    em { {render_parts(parts)} }
                },
                SpanPart::Bold(parts) => rsx! {
                    strong { {render_parts(parts)} }
                },
                SpanPart::BoldItalic(parts) => rsx! {
                    strong {
                        em { {render_parts(parts)} }
                    }
                },
                SpanPart::Code(text) => rsx! {
                    code { class: "font-normal rounded-sm px-1 bg-view-foregroundnormal/10", "{text}" }
                },
            }
        }
    }
}
