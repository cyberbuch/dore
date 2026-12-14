use crate::i18n;
use dioxus::prelude::*;

const CONSENT_KEY: &str = "doshop_consent";

#[cfg(feature = "web")]
fn read_consent() -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()
        .flatten()?
        .get_item(CONSENT_KEY)
        .ok()
        .flatten()
}

#[cfg(not(feature = "web"))]
fn read_consent() -> Option<String> {
    None
}

#[cfg(feature = "web")]
fn write_consent(value: &str) {
    if let Some(w) = web_sys::window() {
        if let Ok(Some(s)) = w.local_storage() {
            let _ = s.set_item(CONSENT_KEY, value);
        }
    }
}

#[cfg(not(feature = "web"))]
fn write_consent(_value: &str) {}

/// GDPR cookie банер — показва се веднъж, докато потребителят не избере.
/// Изборът се пази в localStorage (`doshop_consent` = all | necessary).
#[component]
pub fn ConsentBanner() -> Element {
    i18n::subscribe();
    let mut show = use_signal(|| false);

    use_effect(move || {
        if read_consent().is_none() {
            show.set(true);
        }
    });

    if !show() {
        return rsx! {};
    }

    rsx! {
        div { class: "consent-banner",
            p { class: "consent-text",
                {i18n::t("consent.text")} " "
                Link { to: i18n::url("/privacy"), {i18n::t("footer.privacy")} }
            }
            div { class: "consent-actions",
                button {
                    class: "btn btn-primary btn-sm",
                    onclick: move |_| { write_consent("all"); show.set(false); },
                    {i18n::t("consent.accept")}
                }
                button {
                    class: "btn btn-ghost btn-sm",
                    onclick: move |_| { write_consent("necessary"); show.set(false); },
                    {i18n::t("consent.necessary")}
                }
            }
        }
    }
}
