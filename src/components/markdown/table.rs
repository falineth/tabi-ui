use dioxus::prelude::*;

use super::MarkdownSpan;

#[component]
pub fn TableBlock(table: Vec<Vec<String>>) -> Element {
    let Some((header, rows)) = table.split_first() else {
        return rsx! {};
    };

    rsx! {
        table {
            thead {
                tr {
                    for cell in header {
                        th { class: "border border-view-foregroundnormal/20 p-1",
                            MarkdownSpan { text: cell.clone() }
                        }
                    }
                }
            }
            tbody {
                for row in rows {
                    tr {
                        for cell in row {
                            td { class: "border border-view-foregroundnormal/20 p-1",
                                MarkdownSpan { text: cell.clone() }
                            }
                        }
                    }
                }
            }
        }
    }
}
