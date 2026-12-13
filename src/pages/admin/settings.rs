use crate::components::common::{Alert, Button, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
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

    let settings = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { get_shop_settings(token).await }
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
