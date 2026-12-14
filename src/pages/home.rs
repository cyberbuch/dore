use crate::i18n;
use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    i18n::subscribe();
    // .read() (не .peek()), за да се прерисува след възстановяване на сесията.
    let current = crate::auth::CURRENT_USER.read().clone();
    let authed = current.is_some();
    let title = i18n::t("home.title").to_string();
    let description = i18n::t("home.description").to_string();
    let page_url = format!("{}{}", i18n::site_base(), i18n::url("/"));

    rsx! {
        document::Title { "{title}" }
        document::Meta { name: "description", content: description.clone() }
        document::Meta { property: "og:title", content: title.clone() }
        document::Meta { property: "og:description", content: description.clone() }
        document::Meta { property: "og:type", content: "website" }
        document::Meta { property: "og:url", content: page_url }
        document::Meta { property: "og:site_name", content: "DoShop" }
        document::Meta { name: "twitter:card", content: "summary_large_image" }
        section { class: "hero",
            h1 { {i18n::t("home.hero.title")} }
            p { {i18n::t("home.hero.sub")} }
            if authed {
                p { class: "small", style: "color: rgba(255,255,255,.85);",
                    {i18n::t("home.signed_in_as")} " " "{current.as_ref().map(|u| u.email.clone()).unwrap_or_default()}"
                }
            } else {
                div { class: "hero-actions",
                    Link { to: i18n::url("/register"), class: "btn btn-on-dark", {i18n::t("nav.register")} }
                    Link { to: i18n::url("/login"), class: "btn btn-secondary", {i18n::t("nav.login")} }
                }
            }
        }

        h2 { class: "section-title", {i18n::t("home.features.title")} }
        div { class: "features",
            Feature {
                title: i18n::t("home.feature.catalog.title"),
                text: i18n::t("home.feature.catalog.text"),
                icon: rsx! {
                    svg { width: "20", height: "20", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                        path { d: "M3 3h7v7H3zM14 3h7v7h-7zM14 14h7v7h-7zM3 14h7v7H3z" }
                    }
                },
            }
            Feature {
                title: i18n::t("home.feature.checkout.title"),
                text: i18n::t("home.feature.checkout.text"),
                icon: rsx! {
                    svg { width: "20", height: "20", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                        circle { cx: "9", cy: "21", r: "1" }
                        circle { cx: "20", cy: "21", r: "1" }
                        path { d: "M1 1h4l2.68 13.39a2 2 0 0 0 2 1.61h9.72a2 2 0 0 0 2-1.61L23 6H6" }
                    }
                },
            }
            Feature {
                title: i18n::t("home.feature.payments.title"),
                text: i18n::t("home.feature.payments.text"),
                icon: rsx! {
                    svg { width: "20", height: "20", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                        rect { x: "1", y: "4", width: "22", height: "16", rx: "2", ry: "2" }
                        line { x1: "1", y1: "10", x2: "23", y2: "10" }
                    }
                },
            }
            Feature {
                title: i18n::t("home.feature.account.title"),
                text: i18n::t("home.feature.account.text"),
                icon: rsx! {
                    svg { width: "20", height: "20", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                        path { d: "M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2" }
                        circle { cx: "12", cy: "7", r: "4" }
                    }
                },
            }
        }
    }
}

#[component]
fn Feature(title: String, text: String, icon: Element) -> Element {
    rsx! {
        div { class: "feature",
            div { class: "feature-icon", {icon} }
            h3 { "{title}" }
            p { "{text}" }
        }
    }
}
