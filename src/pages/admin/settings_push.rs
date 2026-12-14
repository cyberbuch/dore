use crate::components::common::{Alert, Button};
use crate::i18n::{self, tr};
use crate::pages::push_api::{push_broadcast, push_send_test};
use dioxus::prelude::*;

/// Карта за web push в Админ → Настройки: тест към своите устройства и
/// изпращане до всички абонаменти.
#[component]
pub fn PushCard() -> Element {
    i18n::subscribe();

    let mut title = use_signal(String::new);
    let mut body = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut notice = use_signal(|| None::<String>);

    let result_message = |ok: usize, failed: usize| {
        i18n::t("push.sent")
            .replace("{ok}", &ok.to_string())
            .replace("{failed}", &failed.to_string())
    };

    rsx! {
        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("push.admin_title")} }
            p { class: "hint", {i18n::t("push.admin_hint")} }

            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if let Some(msg) = notice().as_ref() {
                Alert { message: msg.clone(), alert_type: Some("success".to_string()) }
            }

            div { class: "form-group",
                label { class: "label", {i18n::t("push.test_title")} }
                input {
                    class: "input",
                    value: "{title}",
                    oninput: move |e| title.set(e.value()),
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("push.test_body")} }
                input {
                    class: "input",
                    value: "{body}",
                    oninput: move |e| body.set(e.value()),
                }
            }

            div { style: "display: flex; gap: 10px;",
                Button {
                    text: i18n::t("push.send_test").to_string(),
                    disabled: Some(busy()),
                    onclick: move |_| {
                        let t = if title().trim().is_empty() {
                            i18n::t("push.test_title").to_string()
                        } else {
                            title().trim().to_string()
                        };
                        let b = if body().trim().is_empty() {
                            i18n::t("push.test_body").to_string()
                        } else {
                            body().trim().to_string()
                        };
                        let token = crate::auth::sess_token();
                        busy.set(true);
                        error.set(None);
                        notice.set(None);
                        spawn(async move {
                            match push_send_test(token, t, b, crate::i18n::url("/")).await {
                                Ok((ok, failed)) => notice.set(Some(result_message(ok, failed))),
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                            busy.set(false);
                        });
                    },
                }
                Button {
                    text: i18n::t("push.send_all").to_string(),
                    variant: Some("secondary".to_string()),
                    disabled: Some(busy()),
                    onclick: move |_| {
                        let t = if title().trim().is_empty() {
                            i18n::t("push.test_title").to_string()
                        } else {
                            title().trim().to_string()
                        };
                        let b = if body().trim().is_empty() {
                            i18n::t("push.test_body").to_string()
                        } else {
                            body().trim().to_string()
                        };
                        let token = crate::auth::sess_token();
                        busy.set(true);
                        error.set(None);
                        notice.set(None);
                        spawn(async move {
                            match push_broadcast(token, t, b, crate::i18n::url("/")).await {
                                Ok((ok, failed)) => notice.set(Some(result_message(ok, failed))),
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                            busy.set(false);
                        });
                    },
                }
            }
        }
    }
}
