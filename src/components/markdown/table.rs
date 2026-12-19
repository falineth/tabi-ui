use dioxus::prelude::*;

use super::MarkdownSpan;
use crate::markdown::blocks::TableAlignment;

#[component]
pub fn TableBlock(table: Vec<Vec<String>>, alignment: Vec<TableAlignment>) -> Element {
    let Some((header, rows)) = table.split_first() else {
        return rsx! {};
    };

    rsx! {
        table {
            thead {
                tr {
                    for (index , cell) in header.iter().enumerate() {
                        th {
                            class: "border border-view-foregroundnormal/20 p-1",
                            class: "data-[alignment=left]:text-left data-[alignment=right]:text-right",
                            "data-alignment": "{alignment.get(index).cloned().unwrap_or_default()}",
                            MarkdownSpan { text: cell.clone() }
                        }
                    }
                }
            }
            tbody {
                for row in rows {
                    tr {
                        for (index , cell) in row.iter().enumerate() {
                            td {
                                class: "border border-view-foregroundnormal/20 p-1",
                                class: "data-[alignment=right]:text-right data-[alignment=center]:text-center",
                                "data-alignment": "{alignment.get(index).cloned().unwrap_or_default()}",
                                MarkdownSpan { text: cell.clone() }
                            }
                        }
                    }
                }
            }
        }
    }
}
