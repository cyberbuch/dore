use crate::components::common::{Alert, Button, ConfirmModal, Modal};
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::{admin_list_coupons, delete_coupon, save_coupon};
use crate::pages::warehouse_api::stock_product_choices;
use dioxus::prelude::*;

fn usage_text(c: &crate::models::Coupon) -> String {
    if c.max_usage == 0 {
        format!("{} / ∞", c.used_count)
    } else {
        format!("{} / {}", c.used_count, c.max_usage)
    }
}

#[component]
pub fn AdminCoupons() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if !user.as_ref().map(|u| crate::models::has_perm(&u.role, "catalog")).unwrap_or(false) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let mut modal_open = use_signal(|| false);
    let mut delete_id = use_signal(|| None::<String>);
    let mut error = use_signal(|| None::<String>);

    let mut f_code = use_signal(String::new);
    let mut f_type = use_signal(|| "percentage".to_string());
    let mut f_value = use_signal(|| "10".to_string());
    let mut f_min = use_signal(|| "0".to_string());
    let mut f_max = use_signal(|| "0".to_string());
    let mut f_expires = use_signal(String::new);
    let mut f_kind = use_signal(|| "standard".to_string());
    let mut f_auto = use_signal(|| false);
    let mut f_buy = use_signal(String::new);
    let mut f_buy_qty = use_signal(|| "1".to_string());
    let mut f_get = use_signal(String::new);
    let mut f_get_qty = use_signal(|| "1".to_string());

    let choices = use_resource(move || {
        let token = crate::auth::sess_token();
        async move { stock_product_choices(token).await }
    });

    let coupons = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { admin_list_coupons(token).await }
    })?;

    let rows = match &*coupons.read() {
        None => rsx! { crate::components::common::LoadingSpinner {} },
        Some(Err(e)) => rsx! { Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) } },
        Some(Ok(list)) => {
            let items = list.clone();
            rsx! {
                div { class: "card table-wrap",
                    table { class: "table",
                        thead { tr {
                            th { {i18n::t("admin.coupons.code")} }
                            th { {i18n::t("admin.coupons.type")} }
                            th { {i18n::t("admin.coupons.value")} }
                            th { {i18n::t("admin.coupons.min_order")} }
                            th { {i18n::t("admin.coupons.usage")} }
                            th { {i18n::t("admin.coupons.expires")} }
                            th { "" }
                        } }
                        tbody {
                            for c in items.iter() {
                                tr {
                                    td { "{c.code}" }
                                    td { "{c.discount_type}" }
                                    td { "{c.discount_value}" }
                                    td { "{crate::i18n::money(crate::models::from_cents(c.min_order_cents))}" }
                                    td { "{usage_text(c)}" }
                                    td { class: "muted small", "{c.expires_at.clone().unwrap_or_default()}" }
                                    td {
                                        button {
                                            class: "btn btn-danger btn-sm",
                                            style: "float: right;",
                                            onclick: {
                                                let id = c.id.clone();
                                                move |_| { delete_id.set(Some(id.clone())); }
                                            },
                                            {i18n::t("common.delete")}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        AdminNav {}
        div { class: "page-head", h1 { {i18n::t("admin.coupons.title")} } }

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }

        div { class: "toolbar",
            button {
                class: "btn btn-primary",
                onclick: move |_| {
                    f_code.set(String::new()); f_type.set("percentage".into());
                    f_value.set("10".into()); f_min.set("0".into());
                    f_max.set("0".into()); f_expires.set(String::new());
                    f_kind.set("standard".into()); f_auto.set(false);
                    f_buy.set(String::new()); f_buy_qty.set("1".into());
                    f_get.set(String::new()); f_get_qty.set("1".into());
                    modal_open.set(true);
                },
                {i18n::t("admin.new")}
            }
        }

        {rows}

        Modal {
            is_open: modal_open(),
            title: i18n::t("admin.coupons.new_title"),
            on_close: move |_| modal_open.set(false),
            div { class: "form-grid",
                coupon_field { label: i18n::t("admin.coupons.code"), value: f_code }
                coupon_field { label: i18n::t("admin.coupons.value"), value: f_value }
                coupon_field { label: i18n::t("admin.coupons.min_eur"), value: f_min }
                coupon_field { label: i18n::t("admin.coupons.max_usage"), value: f_max }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.coupons.type")} }
                select {
                    class: "input",
                    value: "{f_type}",
                    onchange: move |e| f_type.set(e.value()),
                    option { value: "percentage", {i18n::t("admin.coupons.percentage")} }
                    option { value: "fixed", {i18n::t("admin.coupons.fixed")} }
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.coupons.expires_hint")} }
                input {
                    class: "input", r#type: "date",
                    value: "{f_expires}",
                    oninput: move |e| f_expires.set(e.value()),
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.coupons.kind")} }
                select {
                    class: "input",
                    value: "{f_kind}",
                    onchange: move |e| f_kind.set(e.value()),
                    option { value: "standard", {i18n::t("admin.coupons.kind_standard")} }
                    option { value: "bogo", {i18n::t("admin.coupons.kind_bogo")} }
                }
            }
            div { class: "form-group",
                label { style: "display: flex; gap: 8px; align-items: center;",
                    input {
                        r#type: "checkbox",
                        checked: f_auto(),
                        onchange: move |e| f_auto.set(e.checked()),
                    }
                    {i18n::t("admin.coupons.auto_apply")}
                }
                p { class: "hint", {i18n::t("admin.coupons.auto_hint")} }
            }
            if f_kind() == "bogo" {
                div { class: "form-grid",
                    div { class: "form-group",
                        label { class: "label", {i18n::t("admin.coupons.buy_product")} }
                        select {
                            class: "input",
                            value: "{f_buy}",
                            onchange: move |e| f_buy.set(e.value()),
                            option { value: "", {i18n::t("admin.warehouses.pick")} }
                            for p in choices.read().as_ref().and_then(|r| r.as_ref().ok()).map(|l| l.clone()).unwrap_or_default().iter() {
                                option { value: "{p.id}", "{p.name}" }
                            }
                        }
                    }
                    coupon_field { label: i18n::t("admin.coupons.buy_qty"), value: f_buy_qty }
                    div { class: "form-group",
                        label { class: "label", {i18n::t("admin.coupons.get_product")} }
                        select {
                            class: "input",
                            value: "{f_get}",
                            onchange: move |e| f_get.set(e.value()),
                            option { value: "", {i18n::t("admin.warehouses.pick")} }
                            for p in choices.read().as_ref().and_then(|r| r.as_ref().ok()).map(|l| l.clone()).unwrap_or_default().iter() {
                                option { value: "{p.id}", "{p.name}" }
                            }
                        }
                    }
                    coupon_field { label: i18n::t("admin.coupons.get_qty"), value: f_get_qty }
                }
            }
            div { style: "display: flex; gap: 10px; justify-content: flex-end; margin-top: 8px;",
                Button {
                    text: i18n::t("common.save").to_string(),
                    onclick: move |_| {
                        let min = crate::models::to_cents(f_min().trim().parse::<f64>().unwrap_or(0.0));
                        let max = f_max().trim().parse::<i64>().unwrap_or(0);
                        let expires = if f_expires().trim().is_empty() { None } else { Some(f_expires()) };
                        let token = crate::auth::sess_token();
                        let kind = f_kind();
                        let buy = f_buy();
                        let get = f_get();
                        let buy_qty = f_buy_qty().trim().parse::<i64>().unwrap_or(1);
                        let get_qty = f_get_qty().trim().parse::<i64>().unwrap_or(1);
                        spawn(async move {
                            match save_coupon(
                                token, None, f_code(), f_type(),
                                f_value().trim().parse::<f64>().unwrap_or(0.0),
                                min, max, expires,
                                kind, f_auto(),
                                if buy.is_empty() { None } else { Some(buy) }, buy_qty,
                                if get.is_empty() { None } else { Some(get) }, get_qty,
                            ).await {
                                Ok(_) => { modal_open.set(false); tick += 1; }
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                        });
                    },
                }
                Button {
                    text: i18n::t("common.cancel").to_string(),
                    variant: Some("secondary".to_string()),
                    onclick: move |_| modal_open.set(false),
                }
            }
        }

        if let Some(id) = delete_id() {
            ConfirmModal {
                is_open: true,
                title: i18n::t("admin.coupons.delete_title"),
                message: i18n::t("admin.coupons.delete_text"),
                confirm_label: i18n::t("common.delete"),
                cancel_label: i18n::t("common.cancel"),
                on_confirm: move |_| {
                    let id = id.clone();
                    let token = crate::auth::sess_token();
                    spawn(async move {
                        match delete_coupon(token, id).await {
                            Ok(()) => { delete_id.set(None); tick += 1; }
                            Err(e) => error.set(Some(tr(&e.to_string()))),
                        }
                    });
                },
                on_cancel: move |_| delete_id.set(None),
            }
        }
    }
}

#[component]
fn coupon_field(label: String, value: Signal<String>) -> Element {
    rsx! {
        div { class: "form-group",
            label { class: "label", "{label}" }
            input { class: "input", value: "{value}", oninput: move |e| value.set(e.value()) }
        }
    }
}
