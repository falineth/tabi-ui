use std::path::PathBuf;

use dioxus::desktop::use_window;
use dioxus::prelude::*;
use rfd::AsyncFileDialog;

use crate::{DialogContext, DialogOverlay, use_portal};

#[component]
pub fn FolderPickerDialog(open: Signal<bool>, on_select: Callback<PathBuf>) -> Element {
    /*

       State

    */

    let open_memo = use_memo(move || *open.read());

    /*

       Callbacks

    */

    let set_open = use_callback(move |value: bool| {
        if !value {
            // TODO: call on selection callback
        }
    });

    /*

       Hooks

    */

    let portal = use_portal();

    use_context_provider(|| DialogContext {
        portal,
        open: open_memo,
        set_open,
    });

    let window = use_window();

    /*

       Effects

    */

    use_effect(move || {
        if !*open.read() {
            return;
        }

        let window = window.window.clone();

        spawn(async move {
            let mut dialog = AsyncFileDialog::new();

            dialog = dialog.set_parent(&window);

            let Some(folder) = dialog.pick_folder().await else {
                open.set(false);
                return;
            };

            on_select.call(folder.path().to_owned());
            open.set(false);
        });
    });

    /*

       Elements

    */

    rsx! {
        DialogOverlay {}
    }
}
