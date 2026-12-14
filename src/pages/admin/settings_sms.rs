use crate::components::common::{Alert, Button};
use crate::i18n::{self, tr};
use crate::pages::sms_api::{get_sms_settings, save_sms_settings, sms_test, SmsSettings};
use dioxus::prelude::*;

/// Карта за SMS плъгина в Админ → Настройки: универсален SMS шлюз.
#[component]
pub fn SmsCard() -> Element {
    i18n::subscribe();

    let mut loaded = use_signal(|| false);
    let mut enabled = use_signal(|| false);
    let mut url = use_signal(String::new);
    let mut api_key = use_signal(String::new);
    let mut sender = use_signal(String::new);
    let mut test_to = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut saved = use_signal(|| false);
    let mut test_ok = use_signal(|| false);

    use_effect(move || {
        if loaded() {
            return;
        }
        let token = crate::auth::sess_token();
        spawn(async move {
            if let Ok(s) = get_sms_settings(token).await {
                enabled.set(s.enabled);
                url.set(s.url);
                api_key.set(s.api_key);
                sender.set(s.sender);
                loaded.set(true);
            }
        });
    });

    rsx! {
        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.sms.title")} }
            p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.sms.hint")} }

            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if saved() {
                Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
            }
            if test_ok() {
                Alert { message: i18n::t("admin.plugins.test_ok").to_string(), alert_type: Some("success".to_string()) }
            }

            div { class: "form-group",
                label { style: "display: flex; gap: 8px; align-items: center;",
                    input {
                        r#type: "checkbox",
                        checked: enabled(),
                        onchange: move |e| enabled.set(e.checked()),
                    }
                    {i18n::t("admin.sms.enabled")}
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.sms.url")} }
                input { class: "input", value: "{url}", oninput: move |e| url.set(e.value()) }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.sms.key")} }
                input { class: "input", value: "{api_key}", oninput: move |e| api_key.set(e.value()) }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.sms.sender")} }
                input { class: "input", value: "{sender}", oninput: move |e| sender.set(e.value()) }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.sms.test_to")} }
                input { class: "input", value: "{test_to}", oninput: move |e| test_to.set(e.value()) }
            }
            div { style: "display: flex; gap: 10px;",
                Button {
                    text: if busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                    disabled: Some(busy()),
                    onclick: move |_| {
                        let s = SmsSettings {
                            enabled: enabled(),
                            url: url(),
                            api_key: api_key(),
                            sender: sender(),
                        };
                        let token = crate::auth::sess_token();
                        busy.set(true);
                        error.set(None);
                        saved.set(false);
                        spawn(async move {
                            match save_sms_settings(token, s).await {
                                Ok(_) => { busy.set(false); saved.set(true); }
                                Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                            }
                        });
                    },
                }
                Button {
                    text: i18n::t("admin.plugins.test").to_string(),
                    variant: Some("secondary".to_string()),
                    disabled: Some(busy()),
                    onclick: move |_| {
                        let to = test_to();
                        if to.trim().is_empty() {
                            error.set(Some(i18n::t("err.validation").to_string()));
                            return;
                        }
                        let token = crate::auth::sess_token();
                        busy.set(true);
                        error.set(None);
                        test_ok.set(false);
                        spawn(async move {
                            match sms_test(token, to).await {
                                Ok(_) => { busy.set(false); test_ok.set(true); }
                                Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                            }
                        });
                    },
                }
            }
        }
    }
}
