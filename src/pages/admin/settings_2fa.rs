use crate::components::common::{Alert, Button};
use crate::i18n::{self, tr};
use crate::pages::twofa_api::{totp_confirm, totp_disable, totp_start, totp_status};
use dioxus::prelude::*;

/// QR (SVG) като data URL за <img>.
fn qr_data_url(qr: &str) -> String {
    use base64::Engine;
    format!(
        "data:image/svg+xml;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(qr.as_bytes())
    )
}

/// Карта „2FA (TOTP)" в Настройки — включване/потвърждаване/изключване.
#[component]
pub fn TwoFactorCard() -> Element {
    i18n::subscribe();

    let mut enabled = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut notice = use_signal(|| None::<String>);

    let mut setup_secret = use_signal(|| None::<String>);
    let mut setup_uri = use_signal(String::new);
    let mut setup_qr = use_signal(|| None::<String>);
    let mut code = use_signal(String::new);
    let mut disable_pw = use_signal(String::new);
    let mut disable_code = use_signal(String::new);

    // Текущо състояние.
    {
        use_effect(move || {
            let token = crate::auth::sess_token();
            spawn(async move {
                if let Ok(on) = totp_status(token).await {
                    enabled.set(on);
                }
            });
        });
    }

    rsx! {
        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.2fa.title")} }
            p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.2fa.hint")} }

            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if let Some(msg) = notice().as_ref() {
                Alert { message: msg.clone(), alert_type: Some("success".to_string()) }
            }

            p { class: "muted small",
                {i18n::t("admin.2fa.status")} ": "
                span { class: if enabled() { "badge badge-success" } else { "badge badge-danger" },
                    {if enabled() { i18n::t("admin.2fa.on") } else { i18n::t("admin.2fa.off") }}
                }
            }

            if !enabled() {
                if let Some(secret) = setup_secret() {
                    if let Some(qr) = setup_qr() {
                        div { style: "margin-bottom: 12px;",
                            img {
                                class: "qr-img",
                                alt: "2FA QR",
                                style: "width: 200px; height: 200px; background: #fff; padding: 8px; border: 1px solid var(--border); border-radius: 8px;",
                                src: {qr_data_url(&qr)}
                            }
                        }
                    }
                    div { class: "form-group",
                        label { class: "label", {i18n::t("admin.2fa.secret")} }
                        code { {secret.clone()} }
                    }
                    p { class: "hint", {i18n::t("admin.2fa.scan_hint")} }
                    div { class: "form-group",
                        label { class: "label", {i18n::t("admin.2fa.code")} }
                        input {
                            class: "input",
                            value: "{code}",
                            oninput: move |e| code.set(e.value()),
                        }
                    }
                    div { style: "display: flex; gap: 10px;",
                        Button {
                            text: i18n::t("admin.2fa.confirm").to_string(),
                            disabled: Some(busy()),
                            onclick: move |_| {
                                let c = code();
                                let token = crate::auth::sess_token();
                                busy.set(true);
                                error.set(None);
                                notice.set(None);
                                spawn(async move {
                                    match totp_confirm(token, c).await {
                                        Ok(true) => {
                                            enabled.set(true);
                                            setup_secret.set(None);
                                            notice.set(Some(i18n::t("admin.2fa.enabled").to_string()));
                                        }
                                        Ok(false) => error.set(Some(i18n::t("err.2fa_invalid").to_string())),
                                        Err(e) => error.set(Some(tr(&e.to_string()))),
                                    }
                                    busy.set(false);
                                });
                            },
                        }
                        Button {
                            text: i18n::t("common.cancel").to_string(),
                            variant: Some("secondary".to_string()),
                            onclick: move |_| setup_secret.set(None),
                        }
                    }
                } else {
                    Button {
                        text: i18n::t("admin.2fa.start").to_string(),
                        disabled: Some(busy()),
                        onclick: move |_| {
                            let token = crate::auth::sess_token();
                            busy.set(true);
                            error.set(None);
                            spawn(async move {
                                match totp_start(token).await {
                                    Ok(s) => {
                                        setup_uri.set(s.uri.clone());
                                        setup_qr.set(s.qr.clone());
                                        setup_secret.set(Some(s.secret));
                                    }
                                    Err(e) => error.set(Some(tr(&e.to_string()))),
                                }
                                busy.set(false);
                            });
                        },
                    }
                }
            } else {
                div { class: "form-group",
                    label { class: "label", {i18n::t("auth.password")} }
                    input {
                        class: "input", r#type: "password",
                        value: "{disable_pw}",
                        oninput: move |e| disable_pw.set(e.value()),
                    }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.2fa.code")} }
                    input {
                        class: "input",
                        value: "{disable_code}",
                        oninput: move |e| disable_code.set(e.value()),
                    }
                }
                Button {
                    text: i18n::t("admin.2fa.disable").to_string(),
                    variant: Some("secondary".to_string()),
                    disabled: Some(busy()),
                    onclick: move |_| {
                        let pw = disable_pw();
                        let c = disable_code();
                        let token = crate::auth::sess_token();
                        busy.set(true);
                        error.set(None);
                        notice.set(None);
                        spawn(async move {
                            match totp_disable(token, pw, c).await {
                                Ok(true) => {
                                    enabled.set(false);
                                    notice.set(Some(i18n::t("admin.2fa.disabled").to_string()));
                                }
                                Ok(false) => error.set(Some(i18n::t("err.2fa_invalid").to_string())),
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
