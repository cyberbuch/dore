use crate::i18n;
use dioxus::prelude::*;

/// Обща страница за правен текст (условия / поверителност).
fn legal_page(title_key: &'static str, paragraphs: &[&'static str]) -> Element {
    rsx! {
        div { class: "page-head", h1 { {i18n::t(title_key)} } }
        div { class: "card legal-page",
            for key in paragraphs {
                p { {i18n::t(key)} }
            }
        }
    }
}

#[component]
pub fn Terms() -> Element {
    i18n::subscribe();
    legal_page(
        "terms.title",
        &["terms.p1", "terms.p2", "terms.p3", "terms.p4"],
    )
}

#[component]
pub fn Privacy() -> Element {
    i18n::subscribe();
    legal_page(
        "privacy.title",
        &["privacy.p1", "privacy.p2", "privacy.p3", "privacy.p4"],
    )
}
