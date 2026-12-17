use crate::components::common::{Alert, Button};
use crate::i18n;
use crate::pages::password_api::reset_password;
use dioxus::prelude::*;

/// Страница за нова парола по токен от имейла (`/reset-password?token=...`).
#[component]
pub fn ResetPassword() -> Element {
    i18n::subscribe();
    let mut token = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut done = use_signal(|| false);

    // Токенът идва като query параметър — четем го в браузъра.
    use_effect(move || {
        #[cfg(feature = "web")]
        if let Some(w) = web_sys::window() {
            if let Ok(search) = w.location().search() {
                for part in search.trim_start_matches('?').split('&') {
                    if let Some(value) = part.strip_prefix("token=") {
                        token.set(value.to_string());
                    }
                }
            }
        }
    });

    let mut submit = move || {
        if busy() {
            return;
        }
        let t = token();
        let p = password();
        let c = confirm();
        if t.trim().is_empty() {
            error.set(Some(i18n::t("err.reset_token_invalid").to_string()));
            return;
        }
        if p != c {
            error.set(Some(i18n::t("err.password_mismatch").to_string()));
            return;
        }
        busy.set(true);
        error.set(None);
        spawn(async move {
            match reset_password(t, p).await {
                Ok(()) => {
                    busy.set(false);
                    done.set(true);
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
                h1 { {i18n::t("reset.title")} }
                p { class: "sub", {i18n::t("reset.hint")} }

                if let Some(err) = error().as_ref() {
                    Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                }
                if done() {
                    Alert { message: i18n::t("reset.done").to_string(), alert_type: Some("success".to_string()) }
                } else {
                    div { class: "form-group",
                        label { class: "label", {i18n::t("auth.password")} }
                        input {
                            class: "input",
                            r#type: "password",
                            value: "{password}",
                            oninput: move |ev| password.set(ev.value()),
                        }
                    }
                    div { class: "form-group",
                        label { class: "label", {i18n::t("auth.confirm_password")} }
                        input {
                            class: "input",
                            r#type: "password",
                            value: "{confirm}",
                            oninput: move |ev| confirm.set(ev.value()),
                            onkeydown: move |ev| { if ev.key() == Key::Enter { submit(); } },
                        }
                    }
                    Button {
                        text: if busy() { i18n::t("auth.register.busy").to_string() } else { i18n::t("reset.action").to_string() },
                        onclick: move |_| submit(),
                        disabled: Some(busy()),
                        block: true,
                    }
                }
                div { class: "auth-alt",
                    Link { to: i18n::url("/login"), {i18n::t("forgot.back")} }
                }
            }
        }
    }
}
