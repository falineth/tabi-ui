use dioxus::prelude::*;

use super::MarkdownSpan;

#[component]
pub fn HeadingBlock(level: u8, text: String) -> Element {
    let content = rsx! {
        MarkdownSpan { text }
    };

    match level {
        1 => rsx! {
            h1 { class: "font-bold text-4xl", {content} }
        },
        2 => rsx! {
            h2 { class: "font-bold text-3xl", {content} }
        },
        3 => rsx! {
            h3 { class: "font-bold text-2xl", {content} }
        },
        4 => rsx! {
            h4 { class: "font-bold text-xl", {content} }
        },
        5 => rsx! {
            h5 { class: "font-bold text-lg", {content} }
        },
        _ => rsx! {
            h6 { class: "font-bold", {content} }
        },
    }
}
