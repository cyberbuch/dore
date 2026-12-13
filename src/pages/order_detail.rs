use crate::components::common::Alert;
use crate::i18n::{self, tr};
use crate::models::{ORDER_STATUS_CANCELLED, ORDER_STATUS_PAID, ORDER_STATUS_PAYMENT_FAILED, ORDER_STATUS_PENDING_PAYMENT};
use crate::pages::order_api::get_order;
use dioxus::prelude::*;

fn status_class(status: &str) -> &'static str {
    match status {
        "new" | "pending_payment" => "badge-warning",
        "paid" | "done" => "badge-success",
        "in-progress" => "badge-info",
        ORDER_STATUS_PAYMENT_FAILED => "badge-danger",
        ORDER_STATUS_CANCELLED => "badge-danger",
        _ => "",
    }
}

#[component]
pub fn OrderDetail(id: String) -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let mut route_id = use_signal(|| id.clone());
    use_effect(move || {
        route_id.set(id.clone());
    });

    let order = use_server_future(move || {
        let token = crate::auth::sess_token();
        let current = route_id();
        async move { get_order(token, current).await }
    })?;

    let mut inv_tick = use_signal(|| 0i32);
    let invoice = use_server_future(move || {
        let token = crate::auth::sess_token();
        let current = route_id();
        let _ = inv_tick();
        async move { crate::pages::invoice_api::get_invoice(token, current).await }
    })?;
    let mut inv_busy = use_signal(|| false);
    let mut inv_error = use_signal(|| None::<String>);

    rsx! {
        div { class: "page-head",
            Link { to: "/products", class: "back-link", "← " {i18n::t("orders.back_products")} }
        }

        match &*order.read() {
            None => rsx! { crate::components::common::LoadingSpinner {} },
            Some(Err(e)) => rsx! {
                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
            },
            Some(Ok(None)) => rsx! {
                div { class: "empty-state",
                    h3 { {i18n::t("orders.not_found")} }
                    Link { to: "/products", class: "btn btn-primary", {i18n::t("orders.back_products")} }
                }
            },
            Some(Ok(Some(o))) => {
                let order_view = o.clone();
                let pending = order_view.status == ORDER_STATUS_PENDING_PAYMENT;
                rsx! {
                    if pending {
                        div { class: "alert alert-warning", {i18n::t("orders.pending_banner")} }
                    }
                    div { class: "card",
                        div { class: "order-head",
                            h1 { {i18n::t("orders.title")} " #" "{order_view.code}" }
                            span { class: "badge {status_class(&order_view.status)}",
                                {i18n::t(order_view.status_key())}
                            }
                        }
                        p { class: "muted small",
                            {i18n::t("orders.date")} ": " "{order_view.created_at.clone().unwrap_or_default()}"
                        }

                        h2 { class: "card-title", style: "margin-top: 20px;", {i18n::t("checkout.lines")} }
                        div { class: "table-wrap",
                            table { class: "table",
                                thead {
                                    tr {
                                        th { {i18n::t("orders.product")} }
                                        th { {i18n::t("orders.qty")} }
                                        th { {i18n::t("orders.unit_price")} }
                                        th { {i18n::t("orders.line_total")} }
                                    }
                                }
                                tbody {
                                    for line in order_view.lines.iter() {
                                        tr {
                                            td {
                                                if let Some(p) = &line.product {
                                                    Link { to: format!("/products/{}", p.id), "{p.name_for(crate::i18n::locale())}" }
                                                } else {
                                                    span { class: "muted", "{line.product_id}" }
                                                }
                                            }
                                            td { "{line.quantity}" }
                                            td { "{i18n::money(crate::models::from_cents(line.unit_price_cents))}" }
                                            td {
                                                "{i18n::money(crate::models::from_cents(
                                                    line.unit_price_cents * line.quantity.max(0)
                                                ))}"
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "order-totals",
                            div { class: "summary-row",
                                span { class: "muted", {i18n::t("orders.subtotal")} }
                                span { "{i18n::money(crate::models::from_cents(order_view.total_cents))}" }
                            }
                            if order_view.discount_cents > 0 {
                                div { class: "summary-row",
                                    span { class: "muted", {i18n::t("orders.discount")} }
                                    span { "- " "{i18n::money(crate::models::from_cents(order_view.discount_cents))}" }
                                }
                            }
                            div { class: "summary-row",
                                span { class: "muted", {i18n::t("orders.shipping")} }
                                span { "{i18n::money(crate::models::from_cents(order_view.shipping_cents))}" }
                            }
                            div { class: "summary-row summary-total",
                                span { {i18n::t("orders.total")} }
                                span { "{i18n::money(crate::models::from_cents(order_view.final_cents))}" }
                            }
                            if let Some(code) = &order_view.coupon_code {
                                div { class: "summary-row",
                                    span { class: "muted", {i18n::t("orders.coupon")} }
                                    span { "{code}" }
                                }
                            }
                        }

                        if let Some(addr) = &order_view.address {
                            h2 { class: "card-title", style: "margin-top: 20px;", {i18n::t("orders.address")} }
                            div { class: "panel",
                                strong { "{addr.name}" }
                                br {}
                                span { class: "muted small",
                                    "{addr.street}, {addr.city}, {addr.country} — {addr.phone}"
                                }
                            }
                        }

                        if let Some(b) = &order_view.buyer {
                            if b.is_legal() {
                                h2 { class: "card-title", style: "margin-top: 20px;", {i18n::t("orders.buyer")} }
                                div { class: "panel",
                                    strong { "{b.company_name.clone().unwrap_or_default()}" }
                                    br {}
                                    span { class: "muted small",
                                        {i18n::t("checkout.eik")} ": " "{b.eik.clone().unwrap_or_default()}"
                                        if let Some(vat) = &b.vat_number {
                                            " · " {i18n::t("checkout.vat_number")} ": " "{vat}"
                                        }
                                    }
                                }
                            }
                        }

                        {
                            let inv_state = invoice.read().clone();
                            let oid = order_view.id.clone();
                            let paid = order_view.status == ORDER_STATUS_PAID
                                || order_view.status == "done";
                            rsx! {
                                h2 { class: "card-title", style: "margin-top: 20px;", {i18n::t("invoice.title")} }
                                if let Some(err) = inv_error().as_ref() {
                                    Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                                }
                                match inv_state {
                                    None => rsx! { crate::components::common::LoadingSpinner {} },
                                    Some(Err(e)) => rsx! {
                                        Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
                                    },
                                    Some(Ok(Some(inv))) => rsx! {
                                        div { class: "panel",
                                            span { class: "muted", {i18n::t("invoice.number")} ": " }
                                            strong { "{inv.number}" }
                                            span { class: "muted small", style: "margin-left: 12px;", "{inv.date[..10.min(inv.date.len())].to_string()}" }
                                            div { style: "margin-top: 10px;",
                                                Link { to: "/orders/{oid}/invoice", class: "btn btn-secondary btn-sm", {i18n::t("invoice.open")} }
                                            }
                                        }
                                    },
                                    Some(Ok(None)) => rsx! {
                                        div { class: "panel",
                                            if paid && order_view.buyer.as_ref().map(|b| b.is_legal()).unwrap_or(false) {
                                                button {
                                                    class: "btn btn-primary btn-sm",
                                                    disabled: inv_busy(),
                                                    onclick: move |_| {
                                                        let token = crate::auth::sess_token();
                                                        let target = oid.clone();
                                                        inv_busy.set(true);
                                                        spawn(async move {
                                                            match crate::pages::invoice_api::issue_invoice(token, target).await {
                                                                Ok(_) => { inv_busy.set(false); inv_tick += 1; inv_error.set(None); }
                                                                Err(e) => { inv_busy.set(false); inv_error.set(Some(tr(&e.to_string()))); }
                                                            }
                                                        });
                                                    },
                                                    if inv_busy() { {i18n::t("common.loading")} } else { {i18n::t("invoice.issue")} }
                                                }
                                            } else {
                                                p { class: "muted small", {i18n::t("invoice.none")} }
                                            }
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
