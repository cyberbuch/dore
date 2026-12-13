use crate::cart::{self, cart_items};
use crate::components::common::Alert;
use crate::i18n::{self, tr};
use crate::models::{
    shipping_cents, AddressSnapshot, CartItem, OrderLineReq,
};
use crate::pages::order_api::{place_order, validate_coupon, CouponPreview};
use dioxus::prelude::*;

#[component]
pub fn Checkout() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.read().clone();
    let authed = user.is_some();

    let mut name = use_signal(String::new);
    let mut phone = use_signal(String::new);
    let mut street = use_signal(String::new);
    let mut city = use_signal(String::new);
    let mut country = use_signal(String::new);
    // Данни за фактура (юридическо лице)
    let mut buyer_legal = use_signal(|| false);
    let mut company = use_signal(String::new);
    let mut eik = use_signal(String::new);
    let mut vat_number = use_signal(String::new);
    let mut coupon_input = use_signal(String::new);
    let mut preview = use_signal(|| None::<CouponPreview>);
    let mut coupon_error = use_signal(|| None::<String>);
    let mut form_error = use_signal(|| None::<String>);
    let mut conflict = use_signal(|| false);
    let mut placing = use_signal(|| false);

    let items = cart_items();
    let subtotal = cart::subtotal_cents();
    let discount = preview().as_ref().map(|p| p.discount_cents).unwrap_or(0);
    let shipping = shipping_cents(subtotal);
    let total = (subtotal - discount).max(0) + shipping;

    let nav = use_navigator();

    if !authed {
        return rsx! {
            div { class: "empty-state",
                h2 { {i18n::t("checkout.login_required")} }
                Link { to: "/login", class: "btn btn-primary", {i18n::t("checkout.go_login")} }
            }
        };
    }

    rsx! {
        div { class: "page-head", h1 { {i18n::t("checkout.title")} } }

        if let Some(err) = form_error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }
        if conflict() {
            Alert { message: i18n::t("checkout.stock_conflict").to_string(), alert_type: Some("warning".to_string()) }
        }

        div { class: "checkout-layout",
            div { class: "checkout-main",
                div { class: "card",
                    h2 { class: "card-title", {i18n::t("checkout.address_title")} }
                    p { class:"hint", style:"margin-bottom: 14px;", {i18n::t("checkout.address_hint")} }
                    div { class: "form-grid",
                        FieldLine { label: i18n::t("checkout.name"), value: name }
                        FieldLine { label: i18n::t("checkout.phone"), value: phone }
                        FieldLine { label: i18n::t("checkout.street"), value: street }
                        FieldLine { label: i18n::t("checkout.city"), value: city }
                        FieldLine { label: i18n::t("checkout.country"), value: country }
                    }

                    div { style: "margin-top: 18px; border-top: 1px solid var(--border); padding-top: 16px;",
                        label { class: "label", {i18n::t("checkout.invoice_data")} }
                        div { style: "display: flex; gap: 10px; margin-bottom: 12px;",
                            button {
                                class: if !buyer_legal() { "btn btn-secondary btn-sm" } else { "btn btn-ghost btn-sm" },
                                onclick: move |_| buyer_legal.set(false),
                                {i18n::t("checkout.individual")}
                            }
                            button {
                                class: if buyer_legal() { "btn btn-secondary btn-sm" } else { "btn btn-ghost btn-sm" },
                                onclick: move |_| buyer_legal.set(true),
                                {i18n::t("checkout.legal")}
                            }
                        }
                        if buyer_legal() {
                            div { class: "form-grid",
                                FieldLine { label: i18n::t("checkout.company_name"), value: company }
                                FieldLine { label: i18n::t("checkout.eik"), value: eik }
                                FieldLine { label: i18n::t("checkout.vat_number"), value: vat_number }
                            }
                            p { class: "hint", {i18n::t("checkout.vat_hint")} }
                        } else {
                            p { class: "hint", {i18n::t("checkout.individual_note")} }
                        }
                    }
                }

                div { class: "card",
                    h2 { class: "card-title", {i18n::t("checkout.coupon_title")} }
                    div { style: "display: flex; gap: 10px; align-items: center;",
                        input {
                            class: "input",
                            style: "max-width: 220px;",
                            placeholder: i18n::t("checkout.coupon_ph"),
                            value: "{coupon_input}",
                            oninput: move |e| coupon_input.set(e.value()),
                        }
                        button {
                            class: "btn btn-secondary",
                            onclick: move |_| {
                                let code = coupon_input();
                                if code.trim().is_empty() { return; }
                                let amount = cart::subtotal_cents();
                                spawn(async move {
                                    match validate_coupon(code.trim().to_string(), amount).await {
                                        Ok(p) => { preview.set(Some(p)); coupon_error.set(None); }
                                        Err(e) => { preview.set(None); coupon_error.set(Some(tr(&e.to_string()))); }
                                    }
                                });
                            },
                            {i18n::t("checkout.apply")}
                        }
                    }
                    if let Some(err) = coupon_error().as_ref() {
                        p { class: "alert alert-danger", style: "margin-top: 12px;", "{err}" }
                    } else if preview().is_some() {
                        p { class: "alert alert-success", style: "margin-top: 12px;", {i18n::t("checkout.coupon_ok")} }
                    }
                }
            }

            aside { class: "card cart-summary",
                h2 { class: "card-title", {i18n::t("checkout.summary")} }
                div { class: "summary-lines",
                    for item in items.iter() {
                        SummaryLine { item: item.clone() }
                    }
                }
                div { class: "summary-row",
                    span { class: "muted", {i18n::t("orders.subtotal")} }
                    span { "{i18n::money(crate::models::from_cents(subtotal))}" }
                }
                if discount > 0 {
                    div { class: "summary-row",
                        span { class: "muted", {i18n::t("checkout.discount")} }
                        span { "- " "{i18n::money(crate::models::from_cents(discount))}" }
                    }
                }
                div { class: "summary-row",
                    span { class: "muted", {i18n::t("orders.shipping")} }
                    span { if shipping == 0 { {i18n::t("cart.shipping_free")} } else { "{i18n::money(crate::models::from_cents(shipping))}" } }
                }
                div { class: "summary-row summary-total",
                    span { {i18n::t("orders.total")} }
                    span { "{i18n::money(crate::models::from_cents(total))}" }
                }
                button {
                    class: "btn btn-primary btn-block",
                    style: "margin-top: 14px;",
                    disabled: placing() || items.is_empty(),
                    onclick: move |_| {
                        let n = name(); let ph = phone(); let st = street();
                        let c = city(); let co = country();
                        if [n.trim(), ph.trim(), st.trim(), c.trim(), co.trim()].iter().any(|v| v.is_empty()) {
                            form_error.set(Some(i18n::t("checkout.address_validation").to_string()));
                            return;
                        }
                        let addr = AddressSnapshot {
                            name: n.trim().to_string(),
                            phone: ph.trim().to_string(),
                            street: st.trim().to_string(),
                            city: c.trim().to_string(),
                            country: co.trim().to_string(),
                        };
                        let buyer = if buyer_legal() {
                            if company().trim().is_empty() || eik().trim().is_empty() {
                                form_error.set(Some(i18n::t("err.company_required").to_string()));
                                return;
                            }
                            Some(crate::models::BuyerInfo {
                                buyer_type: crate::models::BUYER_LEGAL.to_string(),
                                company_name: Some(company().trim().to_string()),
                                eik: Some(eik().trim().to_string()),
                                vat_number: if vat_number().trim().is_empty() {
                                    None
                                } else {
                                    Some(vat_number().trim().to_string())
                                },
                            })
                        } else {
                            Some(crate::models::BuyerInfo {
                                buyer_type: crate::models::BUYER_INDIVIDUAL.to_string(),
                                ..Default::default()
                            })
                        };
                        let lines: Vec<OrderLineReq> = cart_items()
                            .into_iter()
                            .map(|i| OrderLineReq { product_id: i.product_id, quantity: i.quantity })
                            .collect();
                        let code = preview().as_ref().map(|p| p.code.clone());
                        let token = crate::auth::sess_token();
                        placing.set(true);
                        conflict.set(false);
                        form_error.set(None);
                        spawn(async move {
                            match place_order(token, lines, code, Some(addr), buyer).await {
                                Ok(order) => {
                                    placing.set(false);
                                    cart::clear_cart();
                                    // След поръчката — към страницата за плащане.
                                    nav.push(format!("/checkout/payment/{}", order.id));
                                }
                                Err(e) => {
                                    placing.set(false);
                                    let msg = e.to_string();
                                    if msg.contains("err.insufficient_stock") {
                                        conflict.set(true);
                                    } else {
                                        form_error.set(Some(tr(&msg)));
                                    }
                                }
                            }
                        });
                    },
                    if placing() { {i18n::t("checkout.placing")} } else { {i18n::t("checkout.place_order")} }
                }
            }
        }
    }
}

#[component]
fn FieldLine(label: String, value: Signal<String>) -> Element {
    rsx! {
        div { class: "form-group",
            label { class: "label", "{label} *" }
            input {
                class: "input",
                value: "{value}",
                oninput: move |e| value.set(e.value()),
            }
        }
    }
}

#[component]
fn SummaryLine(item: CartItem) -> Element {
    let line_total = crate::models::to_cents(item.price) * item.quantity.max(0);
    rsx! {
        div { class: "summary-line",
            div { class: "summary-line-info",
                span { class: "summary-line-name", "{item.name}" }
                span { class: "muted small", "{item.quantity} × " "{i18n::money(item.price)}" }
            }
            span { class: "summary-line-price", "{i18n::money(crate::models::from_cents(line_total))}" }
        }
    }
}
