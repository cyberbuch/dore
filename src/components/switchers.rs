use crate::i18n::{self, Locale};
use crate::theme;
use dioxus::prelude::*;

#[component]
pub fn LanguageSwitcher() -> Element {
    i18n::subscribe();
    let current = i18n::locale();
    rsx! {
        div { class: "lang-switch", title: i18n::t("common.language"),
            for loc in [Locale::Bg, Locale::En] {
                button {
                    class: if current == loc { "active" } else { "" },
                    onclick: move |_| i18n::set_locale(loc),
                    "{loc.label()}"
                }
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
