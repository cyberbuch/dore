use crate::components::common::{Alert, Button, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::pages::admin_api::{get_smtp_settings, save_smtp_settings, smtp_test, SmtpSettings};
use crate::pages::password_api::{get_password_reset_enabled, set_password_reset_enabled};
use dioxus::prelude::*;

#[component]
fn smtp_field(label: String, value: Signal<String>) -> Element {
    rsx! {
        div { class: "form-group",
            label { class: "label", "{label}" }
            input { class: "input", value: "{value}", oninput: move |e| value.set(e.value()) }
        }
    }
}

/// Таб „SMTP и възстановяване на парола“: транзакционна поща + настройка на
/// „Забравена парола“ (линкът се праща през тези SMTP настройки).
#[component]
pub fn SmtpCard() -> Element {
    i18n::subscribe();

    let mut tick = use_signal(|| 0i32);
    let mut smtp_loaded = use_signal(|| false);
    let mut f_smtp_host = use_signal(String::new);
    let mut f_smtp_port = use_signal(|| "465".to_string());
    let mut f_smtp_user = use_signal(String::new);
    let mut f_smtp_password = use_signal(String::new);
    let mut f_smtp_from = use_signal(String::new);
    let mut f_smtp_test_to = use_signal(String::new);
    let mut smtp_busy = use_signal(|| false);
    let mut smtp_error = use_signal(|| None::<String>);
    let mut smtp_saved = use_signal(|| false);
    let mut smtp_test_busy = use_signal(|| false);
    let mut smtp_test_ok = use_signal(|| false);

    let smtp = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_smtp_settings(token).await }
    })?;

    if !smtp_loaded() {
        if let Some(Ok(s)) = &*smtp.read() {
            f_smtp_host.set(s.host.clone());
            f_smtp_port.set(s.port.clone());
            f_smtp_user.set(s.user.clone());
            f_smtp_password.set(s.password.clone());
            f_smtp_from.set(s.from.clone());
            if let Some(u) = crate::auth::CURRENT_USER.peek().clone() {
                f_smtp_test_to.set(u.email.clone());
            }
            smtp_loaded.set(true);
        }
    }

    rsx! {
        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.settings.smtp_title")} }
            p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.settings.smtp_hint")} }

            if let Some(err) = smtp_error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if smtp_saved() {
                Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
            }
            if smtp_test_ok() {
                Alert { message: i18n::t("admin.settings.smtp_test_sent").to_string(), alert_type: Some("success".to_string()) }
            }

            match &*smtp.read() {
                None => rsx! { LoadingSpinner {} },
                Some(_) => rsx! {
                    smtp_field { label: i18n::t("admin.settings.smtp_host"), value: f_smtp_host }
                    smtp_field { label: i18n::t("admin.settings.smtp_port"), value: f_smtp_port }
                    smtp_field { label: i18n::t("admin.settings.smtp_user"), value: f_smtp_user }
                    div { class: "form-group",
                        label { class: "label", {i18n::t("admin.settings.smtp_password")} }
                        input {
                            r#type: "password",
                            class: "input",
                            value: "{f_smtp_password}",
                            oninput: move |e| f_smtp_password.set(e.value()),
                        }
                    }
                    smtp_field { label: i18n::t("admin.settings.smtp_from"), value: f_smtp_from }

                    div { style: "display: flex; gap: 10px; align-items: flex-end; flex-wrap: wrap;",
                        div { class: "form-group", style: "flex: 1; min-width: 220px;",
                            label { class: "label", {i18n::t("admin.settings.smtp_test_to")} }
                            input {
                                class: "input",
                                value: "{f_smtp_test_to}",
                                oninput: move |e| f_smtp_test_to.set(e.value()),
                            }
                        }
                        Button {
                            text: if smtp_test_busy() { i18n::t("common.loading") } else { i18n::t("admin.settings.smtp_test") },
                            disabled: Some(smtp_test_busy()),
                            onclick: move |_| {
                                let token = crate::auth::sess_token();
                                let to = f_smtp_test_to().trim().to_string();
                                if to.is_empty() {
                                    smtp_error.set(Some(i18n::t("err.email_invalid").to_string()));
                                    return;
                                }
                                smtp_test_busy.set(true);
                                smtp_error.set(None);
                                smtp_test_ok.set(false);
                                spawn(async move {
                                    match smtp_test(token, to).await {
                                        Ok(_) => { smtp_test_busy.set(false); smtp_test_ok.set(true); }
                                        Err(e) => { smtp_test_busy.set(false); smtp_error.set(Some(tr(&e.to_string()))); }
                                    }
                                });
                            },
                        }
                        Button {
                            text: if smtp_busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                            disabled: Some(smtp_busy()),
                            onclick: move |_| {
                                let token = crate::auth::sess_token();
                                let s = SmtpSettings {
                                    host: f_smtp_host().trim().to_string(),
                                    port: f_smtp_port().trim().to_string(),
                                    user: f_smtp_user().trim().to_string(),
                                    password: f_smtp_password().trim().to_string(),
                                    from: f_smtp_from().trim().to_string(),
                                };
                                smtp_busy.set(true);
                                smtp_error.set(None);
                                smtp_saved.set(false);
                                smtp_test_ok.set(false);
                                spawn(async move {
                                    match save_smtp_settings(token, s).await {
                                        Ok(_) => { smtp_busy.set(false); smtp_saved.set(true); }
                                        Err(e) => { smtp_busy.set(false); smtp_error.set(Some(tr(&e.to_string()))); }
                                    }
                                });
                            },
                        }
                    }
                },
            }
        }
    }
}

/// Карта „Възстановяване на парола“ — включва/изключва „Забравена парола“.
#[component]
pub fn PasswordResetCard() -> Element {
    i18n::subscribe();
    let mut loaded = use_signal(|| false);
    let mut enabled = use_signal(|| true);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut saved = use_signal(|| false);

    use_effect(move || {
        if loaded() {
            return;
        }
        let token = crate::auth::sess_token();
        spawn(async move {
            if let Ok(v) = get_password_reset_enabled(token).await {
                enabled.set(v);
                loaded.set(true);
            }
        });
    });

    rsx! {
        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.pwreset.title")} }
            p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.pwreset.hint")} }

            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if saved() {
                Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
            }

            label { style: "display: flex; align-items: center; gap: 8px; margin-bottom: 14px;",
                input {
                    r#type: "checkbox",
                    checked: enabled(),
                    onchange: move |e| enabled.set(e.checked()),
                }
                {i18n::t("admin.pwreset.enabled")}
            }
            Button {
                text: if busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                disabled: Some(busy()),
                onclick: move |_| {
                    let token = crate::auth::sess_token();
                    let on = enabled();
                    busy.set(true);
                    error.set(None);
                    saved.set(false);
                    spawn(async move {
                        match set_password_reset_enabled(token, on).await {
                            Ok(()) => { busy.set(false); saved.set(true); }
                            Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                        }
                    });
                },
            }
        }
    }
}
