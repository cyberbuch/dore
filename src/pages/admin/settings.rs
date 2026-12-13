use crate::components::common::{Alert, Button, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::{
    get_r2_settings, get_smtp_settings, save_r2_settings, save_smtp_settings, smtp_test,
    R2Settings, SmtpSettings,
};
use crate::pages::invoice_api::{get_shop_settings, save_shop_settings, ShopSettings};
use dioxus::prelude::*;

#[component]
pub fn AdminSettings() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if user.as_ref().map(|u| u.role.as_str()) != Some(ROLE_ADMIN) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let mut loaded = use_signal(|| false);
    let mut f_name = use_signal(String::new);
    let mut f_eik = use_signal(String::new);
    let mut f_vat = use_signal(String::new);
    let mut f_address = use_signal(String::new);
    let mut f_eshop_n = use_signal(String::new);
    let mut f_domain = use_signal(String::new);
    let mut f_eshop_type = use_signal(|| "1".to_string());
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut saved = use_signal(|| false);

    let mut r2_loaded = use_signal(|| false);
    let mut f_r2_account = use_signal(String::new);
    let mut f_r2_access = use_signal(String::new);
    let mut f_r2_secret = use_signal(String::new);
    let mut f_r2_bucket = use_signal(String::new);
    let mut f_r2_public = use_signal(String::new);
    let mut f_r2_endpoint = use_signal(String::new);
    let mut r2_busy = use_signal(|| false);
    let mut r2_error = use_signal(|| None::<String>);
    let mut r2_saved = use_signal(|| false);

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

    let settings = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_shop_settings(token).await }
    })?;

    let r2 = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_r2_settings(token).await }
    })?;

    let smtp = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_smtp_settings(token).await }
    })?;

    // Зареждаме стойностите във формата веднъж при първи отговор.
    if !loaded() {
        if let Some(Ok(s)) = &*settings.read() {
            f_name.set(s.name.clone());
            f_eik.set(s.eik.clone());
            f_vat.set(s.vat_number.clone());
            f_address.set(s.address.clone());
            f_eshop_n.set(s.e_shop_n.clone());
            f_domain.set(s.domain_name.clone());
            f_eshop_type.set(if s.e_shop_type == "2" { "2".into() } else { "1".into() });
            loaded.set(true);
        }
    }

    if !r2_loaded() {
        if let Some(Ok(s)) = &*r2.read() {
            f_r2_account.set(s.account_id.clone());
            f_r2_access.set(s.access_key_id.clone());
            f_r2_secret.set(s.secret_access_key.clone());
            f_r2_bucket.set(s.bucket.clone());
            f_r2_public.set(s.public_base_url.clone());
            f_r2_endpoint.set(s.endpoint.clone());
            r2_loaded.set(true);
        }
    }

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
        AdminNav {}
        div { class: "page-head", h1 { {i18n::t("admin.settings.title")} } }

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }
        if saved() {
            Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
        }

        match &*settings.read() {
            None => rsx! { LoadingSpinner {} },
            Some(_) => rsx! {
                div { class: "card", style: "max-width: 720px;",
                    p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.settings.hint")} }

                    setting_field { label: i18n::t("admin.settings.name"), value: f_name }
                    setting_field { label: i18n::t("checkout.eik"), value: f_eik }
                    setting_field { label: i18n::t("checkout.vat_number"), value: f_vat }
                    div { class: "form-group",
                        label { class: "label", {i18n::t("admin.settings.address")} }
                        textarea {
                            class: "input", rows: 2,
                            value: "{f_address}",
                            oninput: move |e| f_address.set(e.value()),
                        }
                    }
                    setting_field { label: i18n::t("admin.settings.eshop_n"), value: f_eshop_n }
                    setting_field { label: i18n::t("admin.settings.domain"), value: f_domain }
                    div { class: "form-group",
                        label { class: "label", {i18n::t("admin.settings.eshop_type")} }
                        select {
                            class: "input",
                            style: "max-width: 260px;",
                            value: "{f_eshop_type}",
                            onchange: move |e| f_eshop_type.set(e.value()),
                            option { value: "1", {i18n::t("admin.settings.own_domain")} }
                            option { value: "2", {i18n::t("admin.settings.platform")} }
                        }
                    }

                    Button {
                        text: if busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                        disabled: Some(busy()),
                        onclick: move |_| {
                            // Валидация на идентификаторите преди запазване.
                            if let Err(key) = crate::validate::validate_eik(&f_eik()) {
                                error.set(Some(i18n::t(key).to_string()));
                                return;
                            }
                            if let Err(key) = crate::validate::validate_vat_number(&f_vat()) {
                                error.set(Some(i18n::t(key).to_string()));
                                return;
                            }
                            let token = crate::auth::sess_token();
                            let s = ShopSettings {
                                name: f_name(),
                                eik: f_eik(),
                                vat_number: f_vat(),
                                address: f_address(),
                                e_shop_n: f_eshop_n(),
                                domain_name: f_domain(),
                                e_shop_type: f_eshop_type(),
                            };
                            busy.set(true);
                            error.set(None);
                            saved.set(false);
                            spawn(async move {
                                match save_shop_settings(token, s).await {
                                    Ok(_) => { busy.set(false); saved.set(true); }
                                    Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                                }
                            });
                        },
                    }
                }

                div { class: "card", style: "max-width: 720px; margin-top: 20px;",
                    h2 { style: "margin-top: 0;", {i18n::t("admin.settings.r2_title")} }
                    p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.settings.r2_hint")} }

                    if let Some(err) = r2_error().as_ref() {
                        Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                    }
                    if r2_saved() {
                        Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
                    }

                    match &*r2.read() {
                        None => rsx! { LoadingSpinner {} },
                        Some(_) => rsx! {
                            setting_field { label: i18n::t("admin.settings.r2_account"), value: f_r2_account }
                            setting_field { label: i18n::t("admin.settings.r2_access"), value: f_r2_access }
                            div { class: "form-group",
                                label { class: "label", {i18n::t("admin.settings.r2_secret")} }
                                input {
                                    r#type: "password",
                                    class: "input",
                                    value: "{f_r2_secret}",
                                    oninput: move |e| f_r2_secret.set(e.value()),
                                }
                            }
                            setting_field { label: i18n::t("admin.settings.r2_bucket"), value: f_r2_bucket }
                            setting_field { label: i18n::t("admin.settings.r2_public"), value: f_r2_public }
                            setting_field { label: i18n::t("admin.settings.r2_endpoint"), value: f_r2_endpoint }

                            Button {
                                text: if r2_busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                                disabled: Some(r2_busy()),
                                onclick: move |_| {
                                    let token = crate::auth::sess_token();
                                    let s = R2Settings {
                                        account_id: f_r2_account().trim().to_string(),
                                        access_key_id: f_r2_access().trim().to_string(),
                                        secret_access_key: f_r2_secret().trim().to_string(),
                                        bucket: f_r2_bucket().trim().to_string(),
                                        public_base_url: f_r2_public().trim().to_string(),
                                        endpoint: f_r2_endpoint().trim().to_string(),
                                    };
                                    r2_busy.set(true);
                                    r2_error.set(None);
                                    r2_saved.set(false);
                                    spawn(async move {
                                        match save_r2_settings(token, s).await {
                                            Ok(_) => { r2_busy.set(false); r2_saved.set(true); }
                                            Err(e) => { r2_busy.set(false); r2_error.set(Some(tr(&e.to_string()))); }
                                        }
                                    });
                                },
                            }
                        },
                    }
                }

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
                            setting_field { label: i18n::t("admin.settings.smtp_host"), value: f_smtp_host }
                            setting_field { label: i18n::t("admin.settings.smtp_port"), value: f_smtp_port }
                            setting_field { label: i18n::t("admin.settings.smtp_user"), value: f_smtp_user }
                            div { class: "form-group",
                                label { class: "label", {i18n::t("admin.settings.smtp_password")} }
                                input {
                                    r#type: "password",
                                    class: "input",
                                    value: "{f_smtp_password}",
                                    oninput: move |e| f_smtp_password.set(e.value()),
                                }
                            }
                            setting_field { label: i18n::t("admin.settings.smtp_from"), value: f_smtp_from }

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
            },
        }
    }
}

#[component]
fn setting_field(label: String, value: Signal<String>) -> Element {
    rsx! {
        div { class: "form-group",
            label { class: "label", "{label}" }
            input { class: "input", value: "{value}", oninput: move |e| value.set(e.value()) }
        }
    }
}
