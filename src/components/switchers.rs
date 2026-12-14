use crate::i18n::{self, Locale};
use crate::theme;
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn LanguageSwitcher() -> Element {
    i18n::subscribe();
    let navigator = use_navigator();
    let current = i18n::locale();
    let path = use_route::<Route>().to_string();
    // Сменянето на език е навигация към същата страница в другия локал —
    // URL-ът е източникът на истина за езика.
    let en_target = if path.starts_with("/en") {
        path.clone()
    } else if path == "/" {
        "/en".to_string()
    } else {
        format!("/en{}", path)
    };
    let bg_target = match path.strip_prefix("/en") {
        // `/en` е само началната страница — българската ѝ е коренът.
        Some("") => "/".to_string(),
        Some(rest) => rest.to_string(),
        None => path.clone(),
    };
    rsx! {
        div { class: "lang-switch", title: i18n::t("common.language"),
            button {
                class: if current == Locale::Bg { "active" } else { "" },
                onclick: move |_| {
                    if current != Locale::Bg {
                        navigator.push(bg_target.clone());
                    }
                },
                "{Locale::Bg.label()}"
            }
            button {
                class: if current == Locale::En { "active" } else { "" },
                onclick: move |_| {
                    if current != Locale::En {
                        navigator.push(en_target.clone());
                    }
                },
                "{Locale::En.label()}"
            }
        }
    }
}

#[component]
pub fn ThemeToggle() -> Element {
    theme::subscribe();
    let dark = theme::theme() == theme::ThemeId::Dark;
    let label = if dark {
        i18n::t("common.theme.light")
    } else {
        i18n::t("common.theme.dark")
    };
    rsx! {
        button {
            class: "icon-btn",
            title: "{label}",
            onclick: move |_| theme::toggle_theme(),
            if dark {
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", width: "18", height: "18",
                    circle { cx: "12", cy: "12", r: "4" }
                    path { d: "M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" }
                }
            } else {
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", width: "18", height: "18",
                    path { d: "M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" }
                }
            }
        }
    }
}
