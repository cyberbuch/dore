use crate::components::common::{Alert, Button};
use crate::i18n::{self, tr};
use crate::models::{
    format_money, Order, ORDER_STATUS_CANCELLED, ORDER_STATUS_DONE, ORDER_STATUS_PAID,
    ORDER_STATUS_PAYMENT_FAILED, ORDER_STATUS_PENDING_PAYMENT,
};
use crate::pages::admin_api::{payment_providers, PaymentPluginInfo};
use crate::pages::payment_api::create_payment_session;
use dioxus::prelude::*;
#[cfg(feature = "web")]
use wasm_bindgen::JsCast;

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
    let mut provider = use_signal(String::new);
    let mut pay_form = use_signal(|| None::<crate::pages::admin_api::PaymentSession>);

    let providers = use_server_future(move || async move { payment_providers().await })?;
    let enabled: Vec<PaymentPluginInfo> = match &*providers.read() {
        Some(Ok(list)) => list.iter().filter(|p| p.enabled).cloned().collect(),
        _ => vec![],
    };
    let has_providers = !enabled.is_empty();
    let enabled_options = enabled.clone();
    if provider().is_empty() {
        if let Some(first) = enabled.first() {
            provider.set(first.id.clone());
        }
    }

    // Авто-изпращане на платежна форма (напр. Paysera очаква POST).
    use_effect(move || {
        if pay_form().is_some() {
            #[cfg(feature = "web")]
            if let Some(w) = web_sys::window() {
                if let Some(doc) = w.document() {
                    if let Some(el) = doc.get_element_by_id("pay-form") {
                        if let Ok(form) = el.dyn_into::<web_sys::HtmlFormElement>() {
                            let _ = form.submit();
                        }
                    }
                }
            }
        }
    });

    let order = use_server_future(move || {
        let token = crate::auth::sess_token();
        let current = route_id();
        async move { crate::pages::order_api::get_order(token, current).await }
    })?;

    rsx! {
        div { class: "page-head",
            Link { to: i18n::url("/products"), class: "back-link", "← " {i18n::t("orders.back_products")} }
        }

        match &*order.read() {
            None => rsx! { crate::components::common::LoadingSpinner {} },
            Some(Err(e)) => rsx! {
                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
            },
            Some(Ok(None)) => rsx! {
                div { class: "empty-state",
                    h3 { {i18n::t("orders.not_found")} }
                    Link { to: i18n::url("/products"), class: "btn btn-primary", {i18n::t("orders.back_products")} }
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
                                            {line.product.as_ref().map(|p| p.name_for(crate::i18n::locale()).to_string()).unwrap_or_else(|| line.product_id.clone())}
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
                                if enabled_options.len() > 1 {
                                    div { class: "form-group",
                                        label { class: "label", {i18n::t("payment.provider")} }
                                        select {
                                            class: "input",
                                            value: "{provider}",
                                            onchange: move |e| provider.set(e.value()),
                                            for p in enabled_options.iter() {
                                                option { value: "{p.id}", "{p.name}" }
                                            }
                                        }
                                    }
                                }
                                if let Some(form) = pay_form() {
                                    form {
                                        id: "pay-form",
                                        method: "POST",
                                        action: form.form_action.clone().unwrap_or_default(),
                                        style: "display: none;",
                                        for (name, value) in form.form_fields.iter() {
                                            input {
                                                r#type: "hidden",
                                                name: "{name}",
                                                value: "{value}",
                                            }
                                        }
                                    }
                                }
                                Button {
                                    text: if starting() { i18n::t("payment.starting").to_string() } else { i18n::t("payment.pay_card").to_string() },
                                    onclick: move |_| {
                                        let token = token.clone();
                                        let oid = view.id.clone();
                                        let pid = if provider().is_empty() {
                                            enabled.first().map(|p| p.id.clone()).unwrap_or_default()
                                        } else {
                                            provider()
                                        };
                                        starting.set(true);
                                        error.set(None);
                                        pay_form.set(None);
                                        spawn(async move {
                                            match create_payment_session(token, oid, pid).await {
                                                Ok(session) => {
                                                    starting.set(false);
                                                    if let Some(url) = session.url.clone() {
                                                        #[cfg(feature = "web")]
                                                        if let Some(w) = web_sys::window() {
                                                            let _ = w.location().set_href(&url);
                                                        }
                                                        #[cfg(not(feature = "web"))]
                                                        let _ = url;
                                                    } else if session.form_action.is_some() {
                                                        pay_form.set(Some(session));
                                                    }
                                                }
                                                Err(e) => {
                                                    starting.set(false);
                                                    error.set(Some(tr(&e.to_string())));
                                                }
                                            }
                                        });
                                    },
                                    disabled: Some(starting() || !has_providers),
                                    block: true,
                                }
                                if !has_providers {
                                    p { class: "alert alert-warning", {i18n::t("payment.no_providers")} }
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
