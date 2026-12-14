use crate::components::common::{Alert, Button, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin::settings_2fa::TwoFactorCard;
use crate::pages::admin::settings_backup::BackupCard;
use crate::pages::admin::settings_fx::FxCard;
use crate::pages::admin::settings_integrations::IntegrationsCards;
use crate::pages::admin::settings_marketing::MarketingCard;
use crate::pages::admin::settings_push::PushCard;
use crate::pages::admin::settings_sms::SmsCard;
use crate::pages::admin_api::{
    ai_test, boxnow_test, get_ai_settings, get_airwallex_settings, get_boxnow_settings,
    get_econt_settings,
    get_oss_settings, get_paysera_settings, get_r2_settings, get_smtp_settings,
    get_speedy_settings, get_stripe_enabled, plugin_catalog, save_ai_settings,
    save_airwallex_settings, save_boxnow_settings, save_econt_settings, save_oss_settings,
    save_paysera_settings, save_r2_settings, save_smtp_settings, save_speedy_settings,
    save_stripe_enabled, smtp_test, econt_test, speedy_test, AiSettings, AirwallexSettings,
    BoxNowSettings, EcontSettings, PayseraSettings, PluginInfo, R2Settings, SmtpSettings,
    SpeedySettings,
};
use crate::pages::order_api::vies_check;
use crate::pages::invoice_api::{get_shop_settings, save_shop_settings, ShopSettings};
use dioxus::prelude::*;

#[component]
pub fn AdminSettings() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if !user.as_ref().map(|u| crate::models::has_perm(&u.role, "settings")).unwrap_or(false) {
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

    let mut plugins_loaded = use_signal(|| false);
    let mut speedy_loaded = use_signal(|| false);
    let mut plugin_list = use_signal(Vec::<PluginInfo>::new);
    let mut f_econt_enabled = use_signal(|| false);
    let mut f_econt_test_mode = use_signal(|| false);
    let mut f_econt_username = use_signal(String::new);
    let mut f_econt_password = use_signal(String::new);
    let mut f_econt_sender_name = use_signal(String::new);
    let mut f_econt_sender_city = use_signal(String::new);
    let mut f_econt_sender_post = use_signal(String::new);
    let mut f_econt_sender_address = use_signal(String::new);
    let mut f_econt_sender_phone = use_signal(String::new);
    let mut f_econt_sender_email = use_signal(String::new);
    let mut f_econt_sender_office = use_signal(String::new);
    let mut f_econt_key_word = use_signal(String::new);
    let mut f_econt_weight = use_signal(|| "1".to_string());
    let mut econt_busy = use_signal(|| false);
    let mut econt_error = use_signal(|| None::<String>);
    let mut econt_saved = use_signal(|| false);
    let mut econt_test_msg = use_signal(String::new);
    let mut econt_test_busy = use_signal(|| false);

    let mut f_speedy_enabled = use_signal(|| false);
    let mut f_speedy_username = use_signal(String::new);
    let mut f_speedy_password = use_signal(String::new);
    let mut f_speedy_service_id = use_signal(String::new);
    let mut f_speedy_sender_name = use_signal(String::new);
    let mut f_speedy_sender_phone = use_signal(String::new);
    let mut f_speedy_sender_email = use_signal(String::new);
    let mut f_speedy_sender_city = use_signal(String::new);
    let mut f_speedy_sender_post = use_signal(String::new);
    let mut f_speedy_sender_address = use_signal(String::new);
    let mut f_speedy_sender_office = use_signal(String::new);
    let mut f_speedy_weight = use_signal(|| "1".to_string());
    let mut speedy_busy = use_signal(|| false);
    let mut speedy_error = use_signal(|| None::<String>);
    let mut speedy_saved = use_signal(|| false);
    let mut speedy_test_msg = use_signal(String::new);
    let mut speedy_test_busy = use_signal(|| false);

    let mut boxnow_loaded = use_signal(|| false);
    let mut f_boxnow_enabled = use_signal(|| false);
    let mut f_boxnow_test_mode = use_signal(|| false);
    let mut f_boxnow_client_id = use_signal(String::new);
    let mut f_boxnow_client_secret = use_signal(String::new);
    let mut f_boxnow_origin = use_signal(String::new);
    let mut f_boxnow_destination = use_signal(String::new);
    let mut f_boxnow_sender_name = use_signal(String::new);
    let mut f_boxnow_sender_phone = use_signal(String::new);
    let mut f_boxnow_sender_email = use_signal(String::new);
    let mut f_boxnow_weight = use_signal(|| "1".to_string());
    let mut boxnow_busy = use_signal(|| false);
    let mut boxnow_error = use_signal(|| None::<String>);
    let mut boxnow_saved = use_signal(|| false);
    let mut boxnow_test_msg = use_signal(String::new);
    let mut boxnow_test_busy = use_signal(|| false);

    let mut f_oss_enabled = use_signal(|| false);
    let mut f_oss_country = use_signal(|| "BG".to_string());
    let mut f_oss_number = use_signal(String::new);
    let mut oss_test_msg = use_signal(String::new);
    let mut oss_test_busy = use_signal(|| false);
    let mut oss_saved = use_signal(|| false);
    let mut oss_save_busy = use_signal(|| false);
    let mut oss_error = use_signal(|| None::<String>);

    // Плащане
    let mut f_stripe_enabled = use_signal(|| false);
    let mut f_paysera_enabled = use_signal(|| false);
    let mut f_paysera_test = use_signal(|| false);
    let mut f_paysera_project = use_signal(String::new);
    let mut f_paysera_password = use_signal(String::new);
    let mut f_paysera_base = use_signal(String::new);
    let mut paysera_saved = use_signal(|| false);
    let mut paysera_busy = use_signal(|| false);
    let mut paysera_error = use_signal(|| None::<String>);
    let mut f_awx_enabled = use_signal(|| false);
    let mut f_awx_test = use_signal(|| false);
    let mut f_awx_key = use_signal(String::new);
    let mut f_awx_client = use_signal(String::new);
    let mut awx_saved = use_signal(|| false);
    let mut awx_busy = use_signal(|| false);
    let mut awx_error = use_signal(|| None::<String>);
    let mut stripe_saved = use_signal(|| false);
    let mut stripe_busy = use_signal(|| false);

    // AI
    let mut f_ai_provider = use_signal(|| "mistral".to_string());
    let mut f_ai_key = use_signal(String::new);
    let mut f_ai_model = use_signal(String::new);
    let mut ai_saved = use_signal(|| false);
    let mut ai_busy = use_signal(|| false);
    let mut ai_error = use_signal(|| None::<String>);
    let mut ai_info = use_signal(String::new);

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

    let plugins = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { plugin_catalog(token).await }
    })?;

    let econt = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_econt_settings(token).await }
    })?;

    let speedy = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_speedy_settings(token).await }
    })?;

    let boxnow = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_boxnow_settings(token).await }
    })?;

    let oss_set = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_oss_settings(token).await }
    })?;

    let stripe_set = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_stripe_enabled(token).await }
    })?;

    let paysera_set = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_paysera_settings(token).await }
    })?;

    let awx_set = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_airwallex_settings(token).await }
    })?;

    let ai_set = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_ai_settings(token).await }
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

    if !plugins_loaded() {
        if let Some(Ok(list)) = &*plugins.read() {
            plugin_list.set(list.clone());
        }
        if let Some(Ok(s)) = &*econt.read() {
            f_econt_enabled.set(s.enabled);
            f_econt_test_mode.set(s.test_mode);
            f_econt_username.set(s.username.clone());
            f_econt_password.set(s.password.clone());
            f_econt_sender_name.set(s.sender_name.clone());
            f_econt_sender_city.set(s.sender_city.clone());
            f_econt_sender_post.set(s.sender_post_code.clone());
            f_econt_sender_address.set(s.sender_address.clone());
            f_econt_sender_phone.set(s.sender_phone.clone());
            f_econt_sender_email.set(s.sender_email.clone());
            f_econt_sender_office.set(s.sender_office_code.clone());
            f_econt_key_word.set(s.payment_key_word.clone());
            f_econt_weight.set(if s.default_weight.trim().is_empty() {
                "1".to_string()
            } else {
                s.default_weight.clone()
            });
            if f_econt_sender_name().trim().is_empty() {
                f_econt_sender_name.set(f_name());
            }
            if f_econt_sender_address().trim().is_empty() {
                f_econt_sender_address.set(f_address());
            }
            plugins_loaded.set(true);
        }
    }

    if let Some(Ok(s)) = &*speedy.read() {
        if !speedy_loaded() {
            f_speedy_enabled.set(s.enabled);
            f_speedy_username.set(s.username.clone());
            f_speedy_password.set(s.password.clone());
            f_speedy_service_id.set(s.service_id.clone());
            f_speedy_sender_name.set(s.sender_name.clone());
            f_speedy_sender_phone.set(s.sender_phone.clone());
            f_speedy_sender_email.set(s.sender_email.clone());
            f_speedy_sender_city.set(s.sender_city.clone());
            f_speedy_sender_post.set(s.sender_post_code.clone());
            f_speedy_sender_address.set(s.sender_address.clone());
            f_speedy_sender_office.set(s.sender_office_id.clone());
            f_speedy_weight.set(if s.default_weight.trim().is_empty() {
                "1".to_string()
            } else {
                s.default_weight.clone()
            });
            if f_speedy_sender_name().trim().is_empty() {
                f_speedy_sender_name.set(f_name());
            }
            if f_speedy_sender_address().trim().is_empty() {
                f_speedy_sender_address.set(f_address());
            }
            speedy_loaded.set(true);
        }
    }

    if !boxnow_loaded() {
        if let Some(Ok(s)) = &*boxnow.read() {
            f_boxnow_enabled.set(s.enabled);
            f_boxnow_test_mode.set(s.test_mode);
            f_boxnow_client_id.set(s.client_id.clone());
            f_boxnow_client_secret.set(s.client_secret.clone());
            f_boxnow_origin.set(s.origin_location_id.clone());
            f_boxnow_destination.set(s.destination_location_id.clone());
            f_boxnow_sender_name.set(s.sender_name.clone());
            f_boxnow_sender_phone.set(s.sender_phone.clone());
            f_boxnow_sender_email.set(s.sender_email.clone());
            f_boxnow_weight.set(if s.default_weight.trim().is_empty() {
                "1".to_string()
            } else {
                s.default_weight.clone()
            });
            if f_boxnow_sender_name().trim().is_empty() {
                f_boxnow_sender_name.set(f_name());
            }
            boxnow_loaded.set(true);
        }
    }

    if let Some(Ok(enabled)) = &*oss_set.read() {
        f_oss_enabled.set(*enabled);
    }

    if let Some(Ok(enabled)) = &*stripe_set.read() {
        f_stripe_enabled.set(*enabled);
    }
    if let Some(Ok(s)) = &*paysera_set.read() {
        f_paysera_enabled.set(s.enabled);
        f_paysera_test.set(s.test_mode);
        f_paysera_project.set(s.project_id.clone());
        f_paysera_password.set(s.project_password.clone());
        f_paysera_base.set(s.public_base_url.clone());
    }
    if let Some(Ok(s)) = &*awx_set.read() {
        f_awx_enabled.set(s.enabled);
        f_awx_test.set(s.test_mode);
        f_awx_key.set(s.api_key.clone());
        f_awx_client.set(s.client_id.clone());
    }
    if let Some(Ok(s)) = &*ai_set.read() {
        f_ai_provider.set(if s.provider == "longcat" { "longcat".to_string() } else { "mistral".to_string() });
        f_ai_key.set(s.api_key.clone());
        f_ai_model.set(s.model.clone());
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

                for p in plugin_list().iter() {
                    div { key: "{p.id}", class: "card", style: "max-width: 720px; margin-top: 20px;",
                        h2 { style: "margin-top: 0;", "{p.name}" }
                        p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.plugins.hint")} }

                        if p.id == "econt" {
                            label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 14px;",
                                input {
                                    r#type: "checkbox",
                                    checked: f_econt_enabled(),
                                    onchange: move |e| f_econt_enabled.set(e.checked()),
                                }
                                {i18n::t("admin.plugins.enable")}
                            }
                        }
                        if p.id == "speedy" {
                            label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 14px;",
                                input {
                                    r#type: "checkbox",
                                    checked: f_speedy_enabled(),
                                    onchange: move |e| f_speedy_enabled.set(e.checked()),
                                }
                                {i18n::t("admin.plugins.enable")}
                            }
                        }
                        if p.id == "boxnow" {
                            label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 14px;",
                                input {
                                    r#type: "checkbox",
                                    checked: f_boxnow_enabled(),
                                    onchange: move |e| f_boxnow_enabled.set(e.checked()),
                                }
                                {i18n::t("admin.plugins.enable")}
                            }
                        }
                        if p.id == "oss" {
                            label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 14px;",
                                input {
                                    r#type: "checkbox",
                                    checked: f_oss_enabled(),
                                    onchange: move |e| f_oss_enabled.set(e.checked()),
                                }
                                {i18n::t("admin.plugins.enable")}
                            }
                        }

                        if p.id == "econt" {
                            setting_field { label: i18n::t("admin.plugins.username"), value: f_econt_username }
                            div { class: "form-group",
                                label { class: "label", {i18n::t("admin.plugins.password")} }
                                input {
                                    r#type: "password",
                                    class: "input",
                                    value: "{f_econt_password}",
                                    oninput: move |e| f_econt_password.set(e.value()),
                                }
                            }
                            label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 14px;",
                                input {
                                    r#type: "checkbox",
                                    checked: f_econt_test_mode(),
                                    onchange: move |e| f_econt_test_mode.set(e.checked()),
                                }
                                {i18n::t("admin.plugins.test_mode")}
                            }
                            setting_field { label: i18n::t("admin.plugins.sender_name"), value: f_econt_sender_name }
                            setting_field { label: i18n::t("admin.plugins.sender_city"), value: f_econt_sender_city }
                            setting_field { label: i18n::t("admin.plugins.sender_post_code"), value: f_econt_sender_post }
                            setting_field { label: i18n::t("admin.plugins.sender_address"), value: f_econt_sender_address }
                            setting_field { label: i18n::t("admin.plugins.sender_phone"), value: f_econt_sender_phone }
                            setting_field { label: i18n::t("admin.plugins.sender_email"), value: f_econt_sender_email }
                            setting_field { label: i18n::t("admin.plugins.sender_office_code"), value: f_econt_sender_office }
                            setting_field { label: i18n::t("admin.plugins.payment_key_word"), value: f_econt_key_word }
                            p { class: "muted", style: "font-size: 0.8rem; margin: 0 0 10px;", {i18n::t("admin.plugins.payment_hint")} }
                            setting_field { label: i18n::t("admin.plugins.default_weight"), value: f_econt_weight }
                        }

                        if p.id == "speedy" {
                            setting_field { label: i18n::t("admin.plugins.username"), value: f_speedy_username }
                            div { class: "form-group",
                                label { class: "label", {i18n::t("admin.plugins.password")} }
                                input {
                                    r#type: "password",
                                    class: "input",
                                    value: "{f_speedy_password}",
                                    oninput: move |e| f_speedy_password.set(e.value()),
                                }
                            }
                            setting_field { label: i18n::t("admin.plugins.service_id"), value: f_speedy_service_id }
                            setting_field { label: i18n::t("admin.plugins.sender_name"), value: f_speedy_sender_name }
                            setting_field { label: i18n::t("admin.plugins.sender_phone"), value: f_speedy_sender_phone }
                            setting_field { label: i18n::t("admin.plugins.sender_email"), value: f_speedy_sender_email }
                            setting_field { label: i18n::t("admin.plugins.sender_city"), value: f_speedy_sender_city }
                            setting_field { label: i18n::t("admin.plugins.sender_post_code"), value: f_speedy_sender_post }
                            setting_field { label: i18n::t("admin.plugins.sender_address"), value: f_speedy_sender_address }
                            setting_field { label: i18n::t("admin.plugins.sender_office_id"), value: f_speedy_sender_office }
                            setting_field { label: i18n::t("admin.plugins.default_weight"), value: f_speedy_weight }
                        }

                        if p.id == "boxnow" {
                            label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 14px;",
                                input {
                                    r#type: "checkbox",
                                    checked: f_boxnow_test_mode(),
                                    onchange: move |e| f_boxnow_test_mode.set(e.checked()),
                                }
                                {i18n::t("admin.plugins.test_mode")}
                            }
                            setting_field { label: i18n::t("admin.plugins.client_id"), value: f_boxnow_client_id }
                            div { class: "form-group",
                                label { class: "label", {i18n::t("admin.plugins.client_secret")} }
                                input {
                                    r#type: "password",
                                    class: "input",
                                    value: "{f_boxnow_client_secret}",
                                    oninput: move |e| f_boxnow_client_secret.set(e.value()),
                                }
                            }
                            setting_field { label: i18n::t("admin.plugins.origin_location_id"), value: f_boxnow_origin }
                            setting_field { label: i18n::t("admin.plugins.destination_location_id"), value: f_boxnow_destination }
                            setting_field { label: i18n::t("admin.plugins.sender_name"), value: f_boxnow_sender_name }
                            setting_field { label: i18n::t("admin.plugins.sender_phone"), value: f_boxnow_sender_phone }
                            setting_field { label: i18n::t("admin.plugins.sender_email"), value: f_boxnow_sender_email }
                            setting_field { label: i18n::t("admin.plugins.default_weight"), value: f_boxnow_weight }
                            p { class: "muted", style: "font-size: 0.8rem; margin: 0 0 10px;", {i18n::t("admin.plugins.boxnow_locker_hint")} }
                        }

                        if p.id == "oss" {
                            p { class: "hint", {i18n::t("admin.plugins.oss_hint")} }
                            div { style: "display: flex; gap: 8px; align-items: flex-end; flex-wrap: wrap; margin-top: 10px;",
                                div { class: "form-group", style: "width: 110px;",
                                    label { class: "label", {i18n::t("checkout.buyer_country")} }
                                    select {
                                        class: "input",
                                        value: "{f_oss_country}",
                                        onchange: move |e| f_oss_country.set(e.value()),
                                        for &(code, label) in crate::models::EU_COUNTRIES {
                                            option { value: "{code}", "{label}" }
                                        }
                                    }
                                }
                                div { class: "form-group",
                                    label { class: "label", {i18n::t("checkout.vat_eu")} }
                                    input {
                                        class: "input",
                                        value: "{f_oss_number}",
                                        oninput: move |e| f_oss_number.set(e.value()),
                                    }
                                }
                                Button {
                                    text: if oss_test_busy() { i18n::t("common.loading") } else { i18n::t("admin.plugins.test") },
                                    disabled: Some(oss_test_busy()),
                                    variant: Some("secondary".to_string()),
                                    onclick: move |_| {
                                        let token = crate::auth::sess_token();
                                        let cc = f_oss_country();
                                        let raw = f_oss_number().trim().to_string();
                                        if raw.is_empty() {
                                            oss_error.set(Some(i18n::t("err.vat_invalid").to_string()));
                                            return;
                                        }
                                        oss_test_busy.set(true);
                                        oss_error.set(None);
                                        oss_test_msg.set(String::new());
                                        spawn(async move {
                                            let num = crate::pages::order_api::strip_country_prefix(&raw, &cc);
                                            match vies_check(token, cc, num).await {
                                                Ok(r) => {
                                                    oss_test_busy.set(false);
                                                    if r.valid {
                                                        oss_test_msg.set(format!("{}: {}", i18n::t("checkout.vies_valid"), r.name));
                                                    } else {
                                                        oss_error.set(Some(i18n::t("checkout.vies_invalid").to_string()));
                                                    }
                                                }
                                                Err(e) => {
                                                    oss_test_busy.set(false);
                                                    oss_error.set(Some(tr(&e.to_string())));
                                                }
                                            }
                                        });
                                    },
                                }
                            }
                        }

                        if p.id == "econt" {
                            if let Some(err) = econt_error().as_ref() {
                            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                        }
                        if !econt_test_msg().is_empty() {
                            Alert { message: econt_test_msg(), alert_type: Some("info".to_string()) }
                        }
                        if econt_saved() {
                            Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
                        }

                        div { style: "display: flex; gap: 10px; flex-wrap: wrap;",
                            Button {
                                text: if econt_test_busy() { i18n::t("common.loading") } else { i18n::t("admin.plugins.test") },
                                disabled: Some(econt_test_busy()),
                                variant: Some("secondary".to_string()),
                                onclick: move |_| {
                                    let token = crate::auth::sess_token();
                                    econt_test_busy.set(true);
                                    econt_error.set(None);
                                    econt_test_msg.set(String::new());
                                    spawn(async move {
                                        match econt_test(token).await {
                                            Ok(name) => {
                                                econt_test_busy.set(false);
                                                econt_test_msg.set(format!("{} {}", i18n::t("admin.plugins.test_ok"), name));
                                            }
                                            Err(e) => {
                                                econt_test_busy.set(false);
                                                econt_error.set(Some(tr(&e.to_string())));
                                            }
                                        }
                                    });
                                },
                            }
                            Button {
                                text: if econt_busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                                disabled: Some(econt_busy()),
                                onclick: move |_| {
                                    let token = crate::auth::sess_token();
                                    let s = EcontSettings {
                                        enabled: f_econt_enabled(),
                                        test_mode: f_econt_test_mode(),
                                        username: f_econt_username().trim().to_string(),
                                        password: f_econt_password().trim().to_string(),
                                        sender_name: f_econt_sender_name().trim().to_string(),
                                        sender_city: f_econt_sender_city().trim().to_string(),
                                        sender_post_code: f_econt_sender_post().trim().to_string(),
                                        sender_address: f_econt_sender_address().trim().to_string(),
                                        sender_phone: f_econt_sender_phone().trim().to_string(),
                                        sender_email: f_econt_sender_email().trim().to_string(),
                                        sender_office_code: f_econt_sender_office().trim().to_string(),
                                        payment_key_word: f_econt_key_word().trim().to_string(),
                                        default_weight: f_econt_weight().trim().to_string(),
                                    };
                                    econt_busy.set(true);
                                    econt_error.set(None);
                                    econt_saved.set(false);
                                    econt_test_msg.set(String::new());
                                    spawn(async move {
                                        match save_econt_settings(token, s).await {
                                            Ok(_) => { econt_busy.set(false); econt_saved.set(true); }
                                            Err(e) => { econt_busy.set(false); econt_error.set(Some(tr(&e.to_string()))); }
                                        }
                                    });
                                },
                            }
                        }
                        }

                        if p.id == "speedy" {
                            if let Some(err) = speedy_error().as_ref() {
                                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                            }
                            if !speedy_test_msg().is_empty() {
                                Alert { message: speedy_test_msg(), alert_type: Some("info".to_string()) }
                            }
                            if speedy_saved() {
                                Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
                            }

                            div { style: "display: flex; gap: 10px; flex-wrap: wrap;",
                                Button {
                                    text: if speedy_test_busy() { i18n::t("common.loading") } else { i18n::t("admin.plugins.test") },
                                    disabled: Some(speedy_test_busy()),
                                    variant: Some("secondary".to_string()),
                                    onclick: move |_| {
                                        let token = crate::auth::sess_token();
                                        speedy_test_busy.set(true);
                                        speedy_error.set(None);
                                        speedy_test_msg.set(String::new());
                                        spawn(async move {
                                            match speedy_test(token).await {
                                                Ok(client_id) => {
                                                    speedy_test_busy.set(false);
                                                    speedy_test_msg.set(format!("{} {}", i18n::t("admin.plugins.test_ok"), client_id));
                                                }
                                                Err(e) => {
                                                    speedy_test_busy.set(false);
                                                    speedy_error.set(Some(tr(&e.to_string())));
                                                }
                                            }
                                        });
                                    },
                                }
                                Button {
                                    text: if speedy_busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                                    disabled: Some(speedy_busy()),
                                    onclick: move |_| {
                                        let token = crate::auth::sess_token();
                                        let s = SpeedySettings {
                                            enabled: f_speedy_enabled(),
                                            username: f_speedy_username().trim().to_string(),
                                            password: f_speedy_password().trim().to_string(),
                                            service_id: f_speedy_service_id().trim().to_string(),
                                            sender_name: f_speedy_sender_name().trim().to_string(),
                                            sender_phone: f_speedy_sender_phone().trim().to_string(),
                                            sender_email: f_speedy_sender_email().trim().to_string(),
                                            sender_city: f_speedy_sender_city().trim().to_string(),
                                            sender_post_code: f_speedy_sender_post().trim().to_string(),
                                            sender_address: f_speedy_sender_address().trim().to_string(),
                                            sender_office_id: f_speedy_sender_office().trim().to_string(),
                                            default_weight: f_speedy_weight().trim().to_string(),
                                        };
                                        speedy_busy.set(true);
                                        speedy_error.set(None);
                                        speedy_saved.set(false);
                                        speedy_test_msg.set(String::new());
                                        spawn(async move {
                                            match save_speedy_settings(token, s).await {
                                                Ok(_) => { speedy_busy.set(false); speedy_saved.set(true); }
                                                Err(e) => { speedy_busy.set(false); speedy_error.set(Some(tr(&e.to_string()))); }
                                            }
                                        });
                                    },
                                }
                            }
                        }

                        if p.id == "boxnow" {
                            if let Some(err) = boxnow_error().as_ref() {
                                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                            }
                            if !boxnow_test_msg().is_empty() {
                                Alert { message: boxnow_test_msg(), alert_type: Some("info".to_string()) }
                            }
                            if boxnow_saved() {
                                Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
                            }

                            div { style: "display: flex; gap: 10px; flex-wrap: wrap;",
                                Button {
                                    text: if boxnow_test_busy() { i18n::t("common.loading") } else { i18n::t("admin.plugins.test") },
                                    disabled: Some(boxnow_test_busy()),
                                    variant: Some("secondary".to_string()),
                                    onclick: move |_| {
                                        let token = crate::auth::sess_token();
                                        boxnow_test_busy.set(true);
                                        boxnow_error.set(None);
                                        boxnow_test_msg.set(String::new());
                                        spawn(async move {
                                            match boxnow_test(token).await {
                                                Ok(info) => {
                                                    boxnow_test_busy.set(false);
                                                    boxnow_test_msg.set(format!("{} {}", i18n::t("admin.plugins.test_ok"), info));
                                                }
                                                Err(e) => {
                                                    boxnow_test_busy.set(false);
                                                    boxnow_error.set(Some(tr(&e.to_string())));
                                                }
                                            }
                                        });
                                    },
                                }
                                Button {
                                    text: if boxnow_busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                                    disabled: Some(boxnow_busy()),
                                    onclick: move |_| {
                                        let token = crate::auth::sess_token();
                                        let s = BoxNowSettings {
                                            enabled: f_boxnow_enabled(),
                                            test_mode: f_boxnow_test_mode(),
                                            client_id: f_boxnow_client_id().trim().to_string(),
                                            client_secret: f_boxnow_client_secret().trim().to_string(),
                                            origin_location_id: f_boxnow_origin().trim().to_string(),
                                            destination_location_id: f_boxnow_destination().trim().to_string(),
                                            sender_name: f_boxnow_sender_name().trim().to_string(),
                                            sender_phone: f_boxnow_sender_phone().trim().to_string(),
                                            sender_email: f_boxnow_sender_email().trim().to_string(),
                                            default_weight: f_boxnow_weight().trim().to_string(),
                                        };
                                        boxnow_busy.set(true);
                                        boxnow_error.set(None);
                                        boxnow_saved.set(false);
                                        boxnow_test_msg.set(String::new());
                                        spawn(async move {
                                            match save_boxnow_settings(token, s).await {
                                                Ok(_) => { boxnow_busy.set(false); boxnow_saved.set(true); }
                                                Err(e) => { boxnow_busy.set(false); boxnow_error.set(Some(tr(&e.to_string()))); }
                                            }
                                        });
                                    },
                                }
                            }
                        }

                        if p.id == "oss" {
                            if let Some(err) = oss_error().as_ref() {
                                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                            }
                            if !oss_test_msg().is_empty() {
                                Alert { message: oss_test_msg(), alert_type: Some("success".to_string()) }
                            }
                            if oss_saved() {
                                Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
                            }
                            div { style: "display: flex; gap: 10px;",
                                Button {
                                    text: if oss_save_busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                                    disabled: Some(oss_save_busy()),
                                    onclick: move |_| {
                                        let token = crate::auth::sess_token();
                                        let enabled = f_oss_enabled();
                                        oss_save_busy.set(true);
                                        oss_error.set(None);
                                        oss_saved.set(false);
                                        oss_test_msg.set(String::new());
                                        spawn(async move {
                                            match save_oss_settings(token, enabled).await {
                                                Ok(_) => { oss_save_busy.set(false); oss_saved.set(true); }
                                                Err(e) => { oss_save_busy.set(false); oss_error.set(Some(tr(&e.to_string()))); }
                                            }
                                        });
                                    },
                                }
                            }
                        }
                    }
                }

                div { class: "card", style: "max-width: 720px; margin-top: 20px;",
                    h2 { style: "margin-top: 0;", {i18n::t("admin.payments.title")} }
                    p { class: "hint", {i18n::t("admin.payments.hint")} }

                    label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 8px;",
                        input { r#type: "checkbox", checked: f_stripe_enabled(), onchange: move |e| f_stripe_enabled.set(e.checked()) }
                        {i18n::t("admin.payments.stripe_enabled")}
                    }
                    p { class: "muted", style: "font-size: 0.8rem; margin: 0 0 10px;", {i18n::t("admin.payments.stripe_hint")} }
                    if stripe_saved() {
                        Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
                    }
                    Button {
                        text: if stripe_busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                        disabled: Some(stripe_busy()),
                        onclick: move |_| {
                            let token = crate::auth::sess_token();
                            let enabled = f_stripe_enabled();
                            stripe_busy.set(true);
                            stripe_saved.set(false);
                            spawn(async move {
                                if let Ok(_) = save_stripe_enabled(token, enabled).await {
                                    stripe_busy.set(false);
                                    stripe_saved.set(true);
                                } else {
                                    stripe_busy.set(false);
                                }
                            });
                        },
                    }

                    h3 { style: "margin: 20px 0 8px;", {i18n::t("admin.payments.paysera_title")} }
                    label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 8px;",
                        input { r#type: "checkbox", checked: f_paysera_enabled(), onchange: move |e| f_paysera_enabled.set(e.checked()) }
                        {i18n::t("admin.plugins.enable")}
                    }
                    label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 8px;",
                        input { r#type: "checkbox", checked: f_paysera_test(), onchange: move |e| f_paysera_test.set(e.checked()) }
                        {i18n::t("admin.plugins.test_mode")}
                    }
                    setting_field { label: i18n::t("admin.payments.project_id"), value: f_paysera_project }
                    div { class: "form-group",
                        label { class: "label", {i18n::t("admin.payments.project_password")} }
                        input { r#type: "password", class: "input", value: "{f_paysera_password}", oninput: move |e| f_paysera_password.set(e.value()) }
                    }
                    setting_field { label: i18n::t("admin.payments.public_base_url"), value: f_paysera_base }
                    if let Some(err) = paysera_error().as_ref() {
                        Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                    }
                    if paysera_saved() {
                        Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
                    }
                    Button {
                        text: if paysera_busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                        disabled: Some(paysera_busy()),
                        onclick: move |_| {
                            let token = crate::auth::sess_token();
                            let s = PayseraSettings {
                                enabled: f_paysera_enabled(),
                                test_mode: f_paysera_test(),
                                project_id: f_paysera_project().trim().to_string(),
                                project_password: f_paysera_password().trim().to_string(),
                                public_base_url: f_paysera_base().trim().to_string(),
                            };
                            paysera_busy.set(true);
                            paysera_error.set(None);
                            paysera_saved.set(false);
                            spawn(async move {
                                match save_paysera_settings(token, s).await {
                                    Ok(_) => { paysera_busy.set(false); paysera_saved.set(true); }
                                    Err(e) => { paysera_busy.set(false); paysera_error.set(Some(tr(&e.to_string()))); }
                                }
                            });
                        },
                    }

                    h3 { style: "margin: 20px 0 8px;", {i18n::t("admin.payments.airwallex_title")} }
                    label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 8px;",
                        input { r#type: "checkbox", checked: f_awx_enabled(), onchange: move |e| f_awx_enabled.set(e.checked()) }
                        {i18n::t("admin.plugins.enable")}
                    }
                    label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 8px;",
                        input { r#type: "checkbox", checked: f_awx_test(), onchange: move |e| f_awx_test.set(e.checked()) }
                        {i18n::t("admin.plugins.test_mode")}
                    }
                    setting_field { label: i18n::t("admin.payments.api_key"), value: f_awx_key }
                    setting_field { label: i18n::t("admin.payments.client_id"), value: f_awx_client }
                    if let Some(err) = awx_error().as_ref() {
                        Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                    }
                    if awx_saved() {
                        Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
                    }
                    Button {
                        text: if awx_busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                        disabled: Some(awx_busy()),
                        onclick: move |_| {
                            let token = crate::auth::sess_token();
                            let s = AirwallexSettings {
                                enabled: f_awx_enabled(),
                                test_mode: f_awx_test(),
                                api_key: f_awx_key().trim().to_string(),
                                client_id: f_awx_client().trim().to_string(),
                            };
                            awx_busy.set(true);
                            awx_error.set(None);
                            awx_saved.set(false);
                            spawn(async move {
                                match save_airwallex_settings(token, s).await {
                                    Ok(_) => { awx_busy.set(false); awx_saved.set(true); }
                                    Err(e) => { awx_busy.set(false); awx_error.set(Some(tr(&e.to_string()))); }
                                }
                            });
                        },
                    }
                }

                div { class: "card", style: "max-width: 720px; margin-top: 20px;",
                    h2 { style: "margin-top: 0;", {i18n::t("admin.ai.title")} }
                    p { class: "hint", {i18n::t("admin.ai.hint")} }
                    div { class: "form-group",
                        label { class: "label", {i18n::t("admin.ai.provider")} }
                        select {
                            class: "input",
                            style: "max-width: 260px;",
                            value: "{f_ai_provider}",
                            onchange: move |e| f_ai_provider.set(e.value()),
                            option { value: "mistral", "Mistral AI" }
                            option { value: "longcat", "LongCat AI" }
                        }
                    }
                    setting_field { label: i18n::t("admin.ai.api_key"), value: f_ai_key }
                    setting_field { label: i18n::t("admin.ai.model"), value: f_ai_model }
                    if let Some(err) = ai_error().as_ref() {
                        Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                    }
                    if !ai_info().is_empty() {
                        Alert { message: ai_info(), alert_type: Some("info".to_string()) }
                    }
                    if ai_saved() {
                        Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
                    }
                    div { style: "display: flex; gap: 10px;",
                        Button {
                            text: if ai_busy() { i18n::t("common.loading") } else { i18n::t("admin.plugins.test") },
                            variant: Some("secondary".to_string()),
                            disabled: Some(ai_busy()),
                            onclick: move |_| {
                                let token = crate::auth::sess_token();
                                ai_busy.set(true);
                                ai_error.set(None);
                                ai_info.set(String::new());
                                spawn(async move {
                                    match ai_test(token).await {
                                        Ok(answer) => { ai_busy.set(false); ai_info.set(format!("{}: {}", i18n::t("admin.plugins.test_ok"), answer)); }
                                        Err(e) => { ai_busy.set(false); ai_error.set(Some(tr(&e.to_string()))); }
                                    }
                                });
                            },
                        }
                        Button {
                            text: i18n::t("common.save").to_string(),
                            onclick: move |_| {
                                let token = crate::auth::sess_token();
                                let s = AiSettings {
                                    provider: f_ai_provider(),
                                    api_key: f_ai_key().trim().to_string(),
                                    model: f_ai_model().trim().to_string(),
                                };
                                ai_busy.set(true);
                                ai_error.set(None);
                                ai_saved.set(false);
                                spawn(async move {
                                    match save_ai_settings(token, s).await {
                                        Ok(_) => { ai_busy.set(false); ai_saved.set(true); }
                                        Err(e) => { ai_busy.set(false); ai_error.set(Some(tr(&e.to_string()))); }
                                    }
                                });
                            },
                        }
                    }
                }
            },
        }

        IntegrationsCards {}
        MarketingCard {}
        SmsCard {}
        FxCard {}
        BackupCard {}
        TwoFactorCard {}
        PushCard {}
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
