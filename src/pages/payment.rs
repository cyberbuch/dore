use crate::components::common::{Alert, Button};
use crate::i18n::{self, tr};
use crate::models::{
    format_money, Order, ORDER_STATUS_CANCELLED, ORDER_STATUS_DONE, ORDER_STATUS_PAID,
    ORDER_STATUS_PAYMENT_FAILED, ORDER_STATUS_PENDING_PAYMENT,
};
use crate::pages::payment_api::create_payment_session;
use dioxus::prelude::*;

fn status_class(status: &str) -> &'static str {
    match status {
        "new" | "pending_payment" => "badge-warning",
        "paid" | "done" => "badge-success",
        "in-progress" => "badge-info",
        _ => "badge-danger",
    }
}

#[component]
pub fn Payment(order_id: String) -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let mut route_id = use_signal(|| order_id.clone());
    use_effect(move || {
        route_id.set(order_id.clone());
    });

    let mut error = use_signal(|| None::<String>);
    let mut starting = use_signal(|| false);

    let order = use_server_future(move || {
        let token = crate::auth::sess_token();
        let current = route_id();
        async move { crate::pages::order_api::get_order(token, current).await }
    })?;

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
                let view = o.clone();
                let paid = view.status == ORDER_STATUS_PAID;
                let pending = view.status == ORDER_STATUS_PENDING_PAYMENT;
                let closed = matches!(
                    view.status.as_str(),
                    ORDER_STATUS_DONE | ORDER_STATUS_CANCELLED | ORDER_STATUS_PAYMENT_FAILED
                );
                let token = crate::auth::sess_token();

                rsx! {
                    if let Some(err) = error().as_ref() {
                        Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                    }

                    div { class: "card payment-card",
                        div { class: "order-head",
                            h1 { {i18n::t("payment.title")} }
                            span { class: "badge {status_class(&view.status)}",
                                {i18n::t(view.status_key())}
                            }
                        }
                        p { class: "muted small",
                            {i18n::t("orders.code")} ": " "{view.code}"
                        }

                        h2 { class: "card-title", style: "margin-top: 18px;", {i18n::t("checkout.lines")} }
                        div { class: "summary-lines",
                            for line in view.lines.iter() {
                                div { class: "summary-line",
                                    div { class: "summary-line-info",
                                        span { class: "summary-line-name",
                                            "{line.quantity} × "
                                            {line.product.as_ref().map(|p| p.name.clone()).unwrap_or_else(|| line.product_id.clone())}
                                        }
                                    }
                                    span { class: "summary-line-price",
                                        "{i18n::money(crate::models::from_cents(line.unit_price_cents * line.quantity.max(0)))}"
                                    }
                                }
                            }
                        }

                        div { class: "order-totals",
                            div { class: "summary-row summary-total",
                                span { {i18n::t("orders.total")} }
                                span { "{i18n::money(crate::models::from_cents(view.final_cents))}" }
                            }
                        }

                        if pending {
                            div { class: "payment-actions",
                                Button {
                                    text: if starting() { i18n::t("payment.starting").to_string() } else { i18n::t("payment.pay_card").to_string() },
                                    onclick: move |_| {
                                        let token = token.clone();
                                        let oid = view.id.clone();
                                        starting.set(true);
                                        error.set(None);
                                        spawn(async move {
                                            match create_payment_session(token, oid).await {
                                                Ok(url) => {
                                                    starting.set(false);
                                                    #[cfg(not(feature = "web"))]
                                                    let _ = &url;
                                                    #[cfg(feature = "web")]
                                                    {
                                                        if let Some(w) = web_sys::window() {
                                                            let _ = w.location().set_href(&url);
                                                        }
                                                    }
                                                }
                                                Err(e) => {
                                                    starting.set(false);
                                                    error.set(Some(tr(&e.to_string())));
                                                }
                                            }
                                        });
                                    },
                                    disabled: Some(starting()),
                                    block: true,
                                }
                                p { class: "hint", style: "margin-top: 10px;",
                                    {i18n::t("payment.hint")}
                                }
                            }
                        } else if paid {
                        div { class: "alert alert-success", {i18n::t("payment.paid_ok")} }
                        } else if closed {
                        div { class: "alert alert-warning", {i18n::t("payment.closed_note")} }
                        }
                    }
                }
            }
        }
    }
}
