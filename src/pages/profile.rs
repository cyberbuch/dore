use crate::components::common::{Alert, Button, ConfirmModal};
use crate::i18n::{self, tr};
use crate::models::Address;
use crate::pages::account_api::{
    change_password, create_address, delete_address, list_addresses, list_wishlist,
    set_default_address, toggle_wishlist, update_address,
};
use dioxus::prelude::*;

#[component]
pub fn Profile() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.read().clone();
    if user.is_none() {
        return rsx! {
            div { class: "empty-state",
                h2 { {i18n::t("checkout.login_required")} }
                Link { to: i18n::url("/login"), class: "btn btn-primary", {i18n::t("checkout.go_login")} }
            }
        };
    }

    rsx! {
        div { class: "page-head",
            h1 { {i18n::t("profile.title")} }
            Link { to: i18n::url("/settings/notifications"), class: "btn btn-ghost btn-sm", style: "margin-left: 12px;", {i18n::t("notifications.title")} }
        }
        div { class: "profile-layout",
            div { class: "profile-main",
                ChangePasswordCard {}
                AddressesCard {}
                BirthdayCard {}
            }
            aside { class: "profile-side",
                WishlistCard {}
            }
        }
    }
}

/// Gate при задължителна смяна на паролата — рендира се вместо цялото
/// приложение (в AppLayout), докато флагът must_change_password е вдигнат.
#[component]
pub fn MustChangePassword() -> Element {
    i18n::subscribe();
    rsx! {
        div { class: "card", style: "max-width: 520px; margin: 48px auto;",
            h2 { class: "card-title", {i18n::t("profile.password_title")} }
            p { {i18n::t("profile.must_change")} }
            ChangePasswordCard {}
        }
    }
}

#[component]
fn ChangePasswordCard() -> Element {
    i18n::subscribe();
    let mut current = use_signal(String::new);
    let mut new_pw = use_signal(String::new);
    let mut confirm = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut ok = use_signal(|| false);
    let mut busy = use_signal(|| false);

    rsx! {
        div { class: "card",
            h2 { class: "card-title", {i18n::t("profile.password_title")} }
            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if ok() {
                Alert { message: i18n::t("profile.password_ok").to_string(), alert_type: Some("success".to_string()) }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("profile.current_password")} }
                input {
                    class: "input", r#type: "password",
                    value: "{current}",
                    oninput: move |e| { current.set(e.value()); ok.set(false); },
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("profile.new_password")} }
                input {
                    class: "input", r#type: "password",
                    value: "{new_pw}",
                    oninput: move |e| { new_pw.set(e.value()); ok.set(false); },
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("auth.confirm_password")} }
                input {
                    class: "input", r#type: "password",
                    value: "{confirm}",
                    oninput: move |e| { confirm.set(e.value()); ok.set(false); },
                }
            }
            Button {
                text: i18n::t("profile.change_password").to_string(),
                variant: Some("secondary".to_string()),
                disabled: Some(busy()),
                onclick: move |_| {
                    let c = current(); let n = new_pw(); let cf = confirm();
                    if n != cf {
                        error.set(Some(i18n::t("err.password_mismatch").to_string()));
                        return;
                    }
                    let token = crate::auth::sess_token();
                    busy.set(true);
                    error.set(None);
                    spawn(async move {
                        match change_password(token, c, n).await {
                            Ok(()) => {
                                busy.set(false);
                                ok.set(true);
                                current.set(String::new());
                                new_pw.set(String::new());
                                confirm.set(String::new());
                                // Сваляме флага, за да се отвори приложението.
                                if let Some(mut u) = crate::auth::CURRENT_USER.peek().clone() {
                                    u.must_change_password = false;
                                    *crate::auth::CURRENT_USER.write() = Some(u);
                                }
                            }
                            Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                        }
                    });
                },
            }
        }
    }
}

#[component]
fn AddressesCard() -> Element {
    i18n::subscribe();
    let mut tick = use_signal(|| 0i32);

    let addresses = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { list_addresses(token).await }
    })?;

    let mut editing = use_signal(|| None::<Address>);
    let mut show_form = use_signal(|| false);
    let mut delete_id = use_signal(|| None::<String>);
    let mut error = use_signal(|| None::<String>);

    // Полетата на формата
    let mut f_name = use_signal(String::new);
    let mut f_phone = use_signal(String::new);
    let mut f_street = use_signal(String::new);
    let mut f_city = use_signal(String::new);
    let mut f_country = use_signal(String::new);

    let list = match &*addresses.read() {
        Some(Ok(list)) => list.clone(),
        Some(Err(e)) => {
            return rsx! {
                div { class: "card",
                    h2 { class: "card-title", {i18n::t("address.title")} }
                    Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
                }
            }
        }
        None => vec![],
    };

    rsx! {
        div { class: "card",
            h2 { class: "card-title", {i18n::t("address.title")} }
            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }

            div { class: "address-list",
                for addr in list.iter() {
                    div { class: "address-row panel",
                        div { class: "address-info",
                            strong { "{addr.name}" }
                            if addr.is_default {
                                span { class: "badge badge-primary", style: "margin-left: 8px;", {i18n::t("address.default_badge")} }
                            }
                            div { class: "muted small",
                                "{addr.street}, " "{addr.city}" ", " "{addr.country}"
                            }
                            div { class: "muted small", "{addr.phone}" }
                        }
                        div { class: "address-actions",
                            button {
                                class: "btn btn-ghost btn-sm",
                                onclick: {
                                    let a = addr.clone();
                                    move |_| {
                                        f_name.set(a.name.clone());
                                        f_phone.set(a.phone.clone());
                                        f_street.set(a.street.clone());
                                        f_city.set(a.city.clone());
                                        f_country.set(a.country.clone());
                                        editing.set(Some(a.clone()));
                                        show_form.set(true);
                                    }
                                },
                                {i18n::t("common.edit")}
                            }
                            button {
                                class: "btn btn-ghost btn-sm",
                                onclick: {
                                    let id = addr.id.clone();
                                    move |_| {
                                        let token = crate::auth::sess_token();
                                        let id = id.clone();
                                        spawn(async move {
                                            let _ = set_default_address(token, id).await;
                                            tick += 1;
                                        });
                                    }
                                },
                                {i18n::t("address.set_default")}
                            }
                            button {
                                class: "btn btn-danger btn-sm",
                                onclick: {
                                    let id = addr.id.clone();
                                    move |_| { delete_id.set(Some(id.clone())); }
                                },
                                {i18n::t("common.delete")}
                            }
                        }
                    }
                }
            }

            if !show_form() {
                button {
                    class: "btn btn-secondary",
                    onclick: move |_| {
                        f_name.set(String::new()); f_phone.set(String::new());
                        f_street.set(String::new()); f_city.set(String::new());
                        f_country.set(String::new());
                        editing.set(None);
                        show_form.set(true);
                    },
                    {i18n::t("address.add")}
                }
            } else {
                div { class: "panel", style: "margin-top: 14px;",
                    div { class: "form-grid",
                        ProfileField { label: i18n::t("checkout.name"), value: f_name }
                        ProfileField { label: i18n::t("checkout.phone"), value: f_phone }
                        ProfileField { label: i18n::t("checkout.street"), value: f_street }
                        ProfileField { label: i18n::t("checkout.city"), value: f_city }
                        ProfileField { label: i18n::t("checkout.country"), value: f_country }
                    }
                    div { style: "display: flex; gap: 10px; margin-top: 12px;",
                        Button {
                            text: i18n::t("common.save").to_string(),
                            onclick: move |_| {
                                let is_edit = editing().is_some();
                                let eid = editing().as_ref().map(|a| a.id.clone()).unwrap_or_default();
                                let n = f_name(); let ph = f_phone(); let st = f_street();
                                let c = f_city(); let co = f_country();
                                let token = crate::auth::sess_token();
                                spawn(async move {
                                    let result = if is_edit {
                                        update_address(token, eid, n, ph, st, c, co).await
                                    } else {
                                        create_address(token, n, ph, st, c, co).await
                                    };
                                    match result {
                                        Ok(_) => { tick += 1; show_form.set(false); editing.set(None); error.set(None); }
                                        Err(e) => error.set(Some(tr(&e.to_string()))),
                                    }
                                });
                            },
                        }
                        Button {
                            text: i18n::t("common.cancel").to_string(),
                            variant: Some("secondary".to_string()),
                            onclick: move |_| { show_form.set(false); editing.set(None); },
                        }
                    }
                }
            }

            if let Some(id) = delete_id() {
                ConfirmModal {
                    is_open: true,
                    title: i18n::t("address.delete_title"),
                    message: i18n::t("address.delete_text"),
                    confirm_label: i18n::t("common.delete"),
                    cancel_label: i18n::t("common.cancel"),
                    on_confirm: move |_| {
                        let id = id.clone();
                        let token = crate::auth::sess_token();
                        spawn(async move {
                            match delete_address(token, id).await {
                                Ok(()) => { tick += 1; delete_id.set(None); }
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                        });
                    },
                    on_cancel: move |_| delete_id.set(None),
                }
            }
        }
    }
}

/// Рожден ден за поздравително писмо (ROADMAP 2.3).
#[component]
fn BirthdayCard() -> Element {
    i18n::subscribe();
    let mut birthday = use_signal(|| {
        crate::auth::CURRENT_USER
            .peek()
            .as_ref()
            .and_then(|u| u.birthday.clone())
            .unwrap_or_default()
    });
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut saved = use_signal(|| false);

    rsx! {
        div { class: "card",
            h2 { class: "card-title", {i18n::t("profile.birthday_title")} }
            p { class: "hint", {i18n::t("profile.birthday_hint")} }
            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if saved() {
                Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("profile.birthday")} }
                input {
                    class: "input",
                    r#type: "date",
                    value: "{birthday}",
                    oninput: move |e| birthday.set(e.value()),
                }
            }
            Button {
                text: i18n::t("common.save").to_string(),
                disabled: Some(busy()),
                onclick: move |_| {
                    let b = birthday();
                    let token = crate::auth::sess_token();
                    busy.set(true);
                    spawn(async move {
                        match crate::pages::account_api::save_birthday(token, b).await {
                            Ok(_) => { busy.set(false); saved.set(true); error.set(None); }
                            Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                        }
                    });
                },
            }
        }
    }
}

#[component]
fn ProfileField(label: String, value: Signal<String>) -> Element {
    rsx! {
        div { class: "form-group",
            label { class: "label", "{label}" }
            input {
                class: "input",
                value: "{value}",
                oninput: move |e| value.set(e.value()),
            }
        }
    }
}

#[component]
fn WishlistCard() -> Element {
    i18n::subscribe();
    let mut tick = use_signal(|| 0i32);

    let wishlist = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { list_wishlist(token).await }
    })?;

    rsx! {
        div { class: "card",
            h2 { class: "card-title", {i18n::t("wishlist.title")} }
            match &*wishlist.read() {
                None => rsx! { crate::components::common::LoadingSpinner {} },
                Some(Err(e)) => rsx! {
                    Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
                },
                Some(Ok(items)) => {
                    if items.is_empty() {
                        rsx! { p { class: "muted", {i18n::t("wishlist.empty")} } }
                    } else {
                        rsx! {
                            div { class: "wishlist-list",
                                for item in items.iter() {
                                    div { class: "wishlist-row",
                                        if let Some(p) = &item.product {
                                            img { class: "wishlist-thumb", src: p.image().unwrap_or_default(), alt: "{p.name_for(crate::i18n::locale())}" }
                                            div { class: "wishlist-info",
                                                Link { to: i18n::url(&format!("/products/{}", p.id)), class: "wishlist-name", "{p.name_for(crate::i18n::locale())}" }
                                                span { class: "wishlist-price", "{crate::i18n::money(p.price)}" }
                                            }
                                        }
                                        button {
                                            class: "btn btn-ghost btn-sm",
                                            onclick: {
                                                let pid = item.product_id.clone();
                                                move |_| {
                                                    let token = crate::auth::sess_token();
                                                    let pid = pid.clone();
                                                    spawn(async move {
                                                        let _ = toggle_wishlist(token, pid).await;
                                                        tick += 1;
                                                    });
                                                }
                                            },
                                            {i18n::t("wishlist.remove")}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
