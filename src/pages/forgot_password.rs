use crate::components::common::{Alert, Button};
use crate::i18n;
use crate::pages::password_api::request_password_reset;
use dioxus::prelude::*;

/// „Забравена парола?“ — изпраща имейл с линк за нова парола.
#[component]
pub fn ForgotPassword() -> Element {
    i18n::subscribe();
    let mut email = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut sent = use_signal(|| false);

    let mut submit = move || {
        if busy() {
            return;
        }
        let e = email().trim().to_string();
        if e.is_empty() {
            error.set(Some(i18n::t("err.email_invalid").to_string()));
            return;
        }
        busy.set(true);
        error.set(None);
        sent.set(false);
        spawn(async move {
            match request_password_reset(e).await {
                Ok(()) => {
                    busy.set(false);
                    sent.set(true);
                }
                Err(err) => {
                    busy.set(false);
                    error.set(Some(crate::i18n::tr(&err.to_string())));
                }
            }
        });
    };

    rsx! {
        div { class: "auth-wrap",
            div { class: "auth-card",
                h1 { {i18n::t("forgot.title")} }
                p { class: "sub", {i18n::t("forgot.hint")} }

                if let Some(err) = error().as_ref() {
                    Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                }
                if sent() {
                    Alert { message: i18n::t("forgot.sent").to_string(), alert_type: Some("success".to_string()) }
                }

                div { class: "form-group",
                    label { class: "label", {i18n::t("auth.email")} }
                    input {
                        class: "input",
                        r#type: "email",
                        value: "{email}",
                        oninput: move |ev| email.set(ev.value()),
                        onkeydown: move |ev| { if ev.key() == Key::Enter { submit(); } },
                    }
                }
                Button {
                    text: if busy() { i18n::t("auth.login.busy").to_string() } else { i18n::t("forgot.action").to_string() },
                    onclick: move |_| submit(),
                    disabled: Some(busy()),
                    block: true,
                }
                div { class: "auth-alt",
                    Link { to: i18n::url("/login"), {i18n::t("forgot.back")} }
                }
            }
        }
    }
}
