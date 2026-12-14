use crate::components::common::{Alert, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::models::ProductVariant;
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::list_variants;
use crate::pages::warehouse_api::{
    stock_levels_list, stock_product_choices, stock_transfer_create, stock_transfers_list,
    warehouse_create, warehouse_set_active, warehouses_list,
};
use dioxus::prelude::*;

/// Мулти-склад (ROADMAP 2.6): складове, наличности и трансфери.
#[component]
pub fn AdminWarehouses() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if !user
        .as_ref()
        .map(|u| crate::models::has_perm(&u.role, "orders"))
        .unwrap_or(false)
    {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let mut error = use_signal(|| None::<String>);
    let mut notice = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let mut new_wh_name = use_signal(String::new);
    let mut tr_from = use_signal(String::new);
    let mut tr_to = use_signal(String::new);
    let mut tr_product = use_signal(String::new);
    let mut tr_variant = use_signal(String::new);
    let mut tr_qty = use_signal(|| "1".to_string());

    let warehouses = use_resource(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { warehouses_list(token).await }
    });
    let levels = use_resource(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { stock_levels_list(token).await }
    });
    let transfers = use_resource(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { stock_transfers_list(token).await }
    });
    let products = use_resource(move || {
        let token = crate::auth::sess_token();
        async move { stock_product_choices(token).await }
    });
    let variants = use_resource(move || {
        let token = crate::auth::sess_token();
        let pid = tr_product();
        async move {
            if pid.trim().is_empty() {
                Ok(Vec::<ProductVariant>::new())
            } else {
                list_variants(token, pid).await
            }
        }
    });

    rsx! {
        AdminNav {}
        div { class: "page-head", h1 { {i18n::t("admin.warehouses.title")} } }
        p { class: "hint", {i18n::t("admin.warehouses.hint")} }

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }
        if let Some(msg) = notice().as_ref() {
            Alert { message: msg.clone(), alert_type: Some("info".to_string()) }
        }

        div { class: "card", style: "max-width: 720px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.warehouses.list")} }
            match &*warehouses.read() {
                None => rsx! { LoadingSpinner {} },
                Some(Err(e)) => rsx! { Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) } },
                Some(Ok(list)) => rsx! {
                    div { class: "table-wrap",
                        table { class: "table",
                            thead { tr {
                                th { {i18n::t("admin.warehouses.name")} }
                                th { {i18n::t("orders.status")} }
                                th { "" }
                            } }
                            tbody {
                                for w in list.iter() {
                                    {
                                        let id = w.id.clone();
                                        let active = w.active;
                                        rsx! {
                                            tr {
                                                td {
                                                    "{w.name}"
                                                    if w.is_default {
                                                        span { class: "badge badge-info", style: "margin-left: 8px;", {i18n::t("admin.warehouses.default")} }
                                                    }
                                                }
                                                td {
                                                    span { class: if active { "badge badge-success" } else { "badge badge-danger" },
                                                        {if active { i18n::t("admin.integrations.api_active") } else { i18n::t("admin.integrations.api_revoked") }}
                                                    }
                                                }
                                                td {
                                                    if !w.is_default {
                                                        button {
                                                            class: "btn btn-ghost btn-sm",
                                                            disabled: busy(),
                                                            onclick: move |_| {
                                                                let id = id.clone();
                                                                let token = crate::auth::sess_token();
                                                                busy.set(true);
                                                                spawn(async move {
                                                                    match warehouse_set_active(token, id, !active).await {
                                                                        Ok(_) => { notice.set(Some(i18n::t("admin.settings.saved").to_string())); tick += 1; }
                                                                        Err(e) => error.set(Some(tr(&e.to_string()))),
                                                                    }
                                                                    busy.set(false);
                                                                });
                                                            },
                                                            {if active { i18n::t("admin.customers.ban") } else { i18n::t("admin.customers.activate") }}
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
                },
            }
            div { class: "form-grid", style: "margin-top: 12px;",
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.warehouses.name")} }
                    input {
                        class: "input",
                        value: "{new_wh_name}",
                        oninput: move |e| new_wh_name.set(e.value()),
                    }
                }
                div { class: "form-group", style: "display: flex; align-items: flex-end;",
                    button {
                        class: "btn btn-primary",
                        disabled: busy(),
                        onclick: move |_| {
                            let name = new_wh_name();
                            if name.trim().is_empty() {
                                error.set(Some(i18n::t("err.validation").to_string()));
                                return;
                            }
                            let token = crate::auth::sess_token();
                            busy.set(true);
                            spawn(async move {
                                match warehouse_create(token, name).await {
                                    Ok(_) => {
                                        notice.set(Some(i18n::t("admin.settings.saved").to_string()));
                                        error.set(None);
                                        new_wh_name.set(String::new());
                                        tick += 1;
                                    }
                                    Err(e) => error.set(Some(tr(&e.to_string()))),
                                }
                                busy.set(false);
                            });
                        },
                        {i18n::t("admin.warehouses.create")}
                    }
                }
            }
        }

        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.warehouses.transfer")} }
            div { class: "form-grid",
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.warehouses.from")} }
                    select {
                        class: "input",
                        value: "{tr_from}",
                        onchange: move |e| tr_from.set(e.value()),
                        option { value: "", {i18n::t("admin.warehouses.pick")} }
                        for w in warehouses.read().as_ref().and_then(|r| r.as_ref().ok()).map(|l| l.clone()).unwrap_or_default().iter() {
                            option { value: "{w.id}", "{w.name}" }
                        }
                    }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.warehouses.to")} }
                    select {
                        class: "input",
                        value: "{tr_to}",
                        onchange: move |e| tr_to.set(e.value()),
                        option { value: "", {i18n::t("admin.warehouses.pick")} }
                        for w in warehouses.read().as_ref().and_then(|r| r.as_ref().ok()).map(|l| l.clone()).unwrap_or_default().iter() {
                            option { value: "{w.id}", "{w.name}" }
                        }
                    }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.warehouses.product")} }
                    select {
                        class: "input",
                        value: "{tr_product}",
                        onchange: move |e| { tr_product.set(e.value()); tr_variant.set(String::new()); },
                        option { value: "", {i18n::t("admin.warehouses.pick")} }
                        for p in products.read().as_ref().and_then(|r| r.as_ref().ok()).map(|l| l.clone()).unwrap_or_default().iter() {
                            option { value: "{p.id}", "{p.name}" }
                        }
                    }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.warehouses.variant")} }
                    select {
                        class: "input",
                        value: "{tr_variant}",
                        onchange: move |e| tr_variant.set(e.value()),
                        option { value: "", {i18n::t("admin.warehouses.no_variant")} }
                        for v in variants.read().as_ref().and_then(|r| r.as_ref().ok()).map(|l| l.clone()).unwrap_or_default().iter() {
                            option { value: "{v.id}", "{v.name}" }
                        }
                    }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("orders.qty")} }
                    input {
                        class: "input",
                        value: "{tr_qty}",
                        oninput: move |e| tr_qty.set(e.value()),
                    }
                }
            }
            button {
                class: "btn btn-primary",
                disabled: busy(),
                onclick: move |_| {
                    let from = tr_from();
                    let to = tr_to();
                    let pid = tr_product();
                    let vid = tr_variant();
                    let qty: i64 = tr_qty().parse().unwrap_or(0);
                    if from.is_empty() || to.is_empty() || pid.is_empty() || qty <= 0 {
                        error.set(Some(i18n::t("err.validation").to_string()));
                        return;
                    }
                    let token = crate::auth::sess_token();
                    busy.set(true);
                    spawn(async move {
                        let vid_opt = if vid.is_empty() { None } else { Some(vid) };
                        match stock_transfer_create(token, from, to, pid, vid_opt, qty).await {
                            Ok(_) => {
                                notice.set(Some(i18n::t("admin.warehouses.transfer_done").to_string()));
                                error.set(None);
                                tick += 1;
                            }
                            Err(e) => error.set(Some(tr(&e.to_string()))),
                        }
                        busy.set(false);
                    });
                },
                {i18n::t("admin.warehouses.transfer")}
            }
        }

        div { class: "card", style: "margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.warehouses.levels")} }
            match &*levels.read() {
                None => rsx! { LoadingSpinner {} },
                Some(Err(e)) => rsx! { Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) } },
                Some(Ok(list)) => rsx! {
                    div { class: "table-wrap",
                        table { class: "table",
                            thead { tr {
                                th { {i18n::t("admin.warehouses.name")} }
                                th { {i18n::t("orders.product")} }
                                th { {i18n::t("admin.warehouses.variant")} }
                                th { {i18n::t("orders.qty")} }
                            } }
                            tbody {
                                for l in list.iter() {
                                    tr {
                                        td { "{l.warehouse_name}" }
                                        td { "{l.product_name}" }
                                        td { class: "muted small", {l.variant_name.clone().unwrap_or_default()} }
                                        td { "{l.quantity}" }
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }

        div { class: "card", style: "margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.warehouses.recent")} }
            match &*transfers.read() {
                None => rsx! { LoadingSpinner {} },
                Some(Err(e)) => rsx! { Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) } },
                Some(Ok(list)) => rsx! {
                    div { class: "table-wrap",
                        table { class: "table",
                            thead { tr {
                                th { {i18n::t("orders.date")} }
                                th { {i18n::t("orders.product")} }
                                th { {i18n::t("orders.qty")} }
                                th { {i18n::t("admin.warehouses.from")} }
                                th { {i18n::t("admin.warehouses.to")} }
                            } }
                            tbody {
                                for t in list.iter() {
                                    tr {
                                        td { class: "muted small",
                                            "{t.created_at.as_deref().map(|d| &d[..16.min(d.len())]).unwrap_or_default()}"
                                        }
                                        td {
                                            "{t.product_name}"
                                            if let Some(v) = t.variant_name.clone() {
                                                span { class: "muted small", " — " "{v}" }
                                            }
                                        }
                                        td { "{t.quantity}" }
                                        td { "{t.from_name}" }
                                        td { "{t.to_name}" }
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}
