use crate::components::common::{Alert, Button};
use crate::i18n::{self, tr};
use crate::pages::marketing_api::newsletter_send;
use dioxus::prelude::*;

/// Карта „Email маркетинг“ за Админ → Настройки: newsletter до всички
/// активни потребители (през опашката notification_event).
#[component]
pub fn MarketingCard() -> Element {
    i18n::subscribe();

    let mut subject = use_signal(String::new);
    let mut body = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut sent = use_signal(|| None::<String>);

    rsx! {
        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.marketing.title")} }
            p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.marketing.hint")} }

            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if let Some(msg) = sent().as_ref() {
                Alert { message: msg.clone(), alert_type: Some("success".to_string()) }
            }

            div { class: "form-group",
                label { class: "label", {i18n::t("admin.marketing.subject")} }
                input {
                    class: "input",
                    value: "{subject}",
                    oninput: move |e| subject.set(e.value()),
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.marketing.body")} }
                textarea {
                    class: "input",
                    rows: "6",
                    value: "{body}",
                    oninput: move |e| body.set(e.value()),
                }
            }
            Button {
                text: if busy() { i18n::t("common.loading") } else { i18n::t("admin.marketing.send") },
                disabled: Some(busy()),
                onclick: move |_| {
                    let s = subject();
                    let b = body();
                    if s.trim().is_empty() || b.trim().is_empty() {
                        error.set(Some(i18n::t("err.validation").to_string()));
                        return;
                    }
                    let token = crate::auth::sess_token();
                    busy.set(true);
                    error.set(None);
                    sent.set(None);
                    spawn(async move {
                        match newsletter_send(token, s, b).await {
                            Ok(n) => {
                                busy.set(false);
                                sent.set(Some(format!("{}: {}", i18n::t("admin.marketing.sent"), n)));
                                subject.set(String::new());
                                body.set(String::new());
                            }
                            Err(e) => {
                                busy.set(false);
                                error.set(Some(tr(&e.to_string())));
                            }
                        }
                    });
                },
            }
        }
    }
}
