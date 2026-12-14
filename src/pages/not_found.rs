use crate::i18n;
use dioxus::prelude::*;

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    i18n::subscribe();
    let path = format!("/{}", segments.join("/"));
    i18n::apply_path(&path);
    rsx! {
        div { class: "empty-state",
            h1 { {i18n::t("common.not_found.title")} }
            p { {i18n::t("common.not_found.text")} }
            code { class: "muted", "{path}" }
            Link { to: i18n::url("/"), class: "btn btn-primary", {i18n::t("common.not_found.back")} }
        }
    }
}
