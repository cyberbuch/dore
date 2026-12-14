use crate::cart::{self, cart_items};
use crate::components::common::Alert;
use crate::i18n::{self, tr};
use crate::models::{
    shipping_cents, AddressSnapshot, CartItem, OrderLineReq,
};
use crate::pages::order_api::{
    oss_enabled, place_order, strip_country_prefix, validate_coupon, vies_check, CouponPreview,
};
use crate::pages::admin_api::ViesResult;
use dioxus::prelude::*;

#[component]
pub fn Checkout() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.read().clone();
    let authed = user.is_some();

    let mut email = use_signal(|| {
        user.as_ref().map(|u| u.email.clone()).unwrap_or_default()
    });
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
    let mut buyer_country = use_signal(|| "BG".to_string());
    let mut vies_checking = use_signal(|| false);
    let mut vies_result = use_signal(|| None::<ViesResult>);
    let mut vies_error = use_signal(|| None::<String>);
    let mut coupon_input = use_signal(String::new);
    let mut preview = use_signal(|| None::<CouponPreview>);
    let mut coupon_error = use_signal(|| None::<String>);
    let mut form_error = use_signal(|| None::<String>);
    let mut conflict = use_signal(|| false);
    let mut placing = use_signal(|| false);
    let mut accept_terms = use_signal(|| false);

    let items = cart_items();
    let subtotal = cart::subtotal_cents();
    let discount = preview().as_ref().map(|p| p.discount_cents).unwrap_or(0);
    let shipping = shipping_cents(subtotal);
    let total = (subtotal - discount).max(0) + shipping;

    // Автоприложима промоция (ROADMAP 2.7) — показва се без код.
    use_effect(move || {
        let lines: Vec<OrderLineReq> = cart_items()
            .into_iter()
            .map(|i| OrderLineReq {
                product_id: i.product_id,
                quantity: i.quantity,
                variant_id: i.variant_id.clone(),
            })
            .collect();
        if lines.is_empty() {
            return;
        }
        spawn(async move {
            if let Ok(p) = validate_coupon(String::new(), lines).await {
                if preview.peek().is_none() {
                    preview.set(Some(p));
                }
            }
        });
    });

    let nav = use_navigator();

    let oss = use_server_future(move || async move { oss_enabled().await })?;
    let oss_on = matches!(&*oss.read(), Some(Ok(true)));

    // Guest checkout е позволен — имейлът е задължителен (за връзка и фактура).
    let _ = authed;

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
                        FieldLine { label: i18n::t("checkout.email"), value: email }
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
                                if oss_on {
                                    div { class: "form-group",
                                        label { class: "label", {i18n::t("checkout.buyer_country")} }
                                        select {
                                            class: "input",
                                            value: "{buyer_country}",
                                            onchange: move |e| {
                                                buyer_country.set(e.value());
                                                vies_result.set(None);
                                                vies_error.set(None);
                                            },
                                            for &(code, label) in crate::models::EU_COUNTRIES {
                                                option { value: "{code}", "{label}" }
                                            }
                                        }
                                    }
                                }
                                if !oss_on || buyer_country() == "BG" {
                                    FieldLine { label: i18n::t("checkout.eik"), value: eik }
                                }
                                FieldLine {
                                    label: if buyer_country() == "BG" {
                                        i18n::t("checkout.vat_number").to_string()
                                    } else {
                                        i18n::t("checkout.vat_eu").to_string()
                                    },
                                    value: vat_number,
                                }
                            }
                            if oss_on {
                                div { style: "display: flex; gap: 8px; align-items: center; margin: 8px 0; flex-wrap: wrap;",
                                    button {
                                        class: "btn btn-secondary btn-sm",
                                        disabled: vies_checking(),
                                        onclick: move |_| {
                                            let cc = buyer_country();
                                            let raw = vat_number();
                                            let num = if cc == "BG" {
                                                let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
                                                if digits.len() >= 9 {
                                                    digits
                                                } else {
                                                    eik().chars().filter(|c| c.is_ascii_digit()).collect()
                                                }
                                            } else {
                                                strip_country_prefix(&raw, &cc)
                                            };
                                            if num.is_empty() {
                                                vies_error.set(Some(i18n::t("err.vat_invalid").to_string()));
                                                return;
                                            }
                                            vies_checking.set(true);
                                            vies_error.set(None);
                                            vies_result.set(None);
                                            let token = crate::auth::sess_token();
                                            spawn(async move {
                                                match vies_check(token, cc.clone(), num).await {
                                                    Ok(r) => {
                                                        if r.valid && company().trim().is_empty() {
                                                            company.set(r.name.clone());
                                                        }
                                                        vies_result.set(Some(r));
                                                    }
                                                    Err(e) => vies_error.set(Some(tr(&e.to_string()))),
                                                }
                                                vies_checking.set(false);
                                            });
                                        },
                                        if vies_checking() { {i18n::t("common.loading")} } else { {i18n::t("checkout.vies_check")} }
                                    }
                                }
                                if let Some(r) = vies_result().as_ref() {
                                    if r.valid {
                                        div { class: "alert alert-success",
                                            {i18n::t("checkout.vies_valid")} ": " "{r.name}" " — " "{r.address}"
                                        }
                                    } else {
                                        div { class: "alert alert-danger", {i18n::t("checkout.vies_invalid")} }
                                    }
                                }
                                if let Some(err) = vies_error().as_ref() {
                                    div { class: "alert alert-danger", "{err}" }
                                }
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
                                let lines: Vec<OrderLineReq> = cart_items()
                                    .into_iter()
                                    .map(|i| OrderLineReq {
                                        product_id: i.product_id,
                                        quantity: i.quantity,
                                        variant_id: i.variant_id.clone(),
                                    })
                                    .collect();
                                spawn(async move {
                                    match validate_coupon(code.trim().to_string(), lines).await {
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
                div { class: "form-group", style: "margin-top: 14px; display: flex; gap: 8px; align-items: flex-start;",
                    input {
                        r#type: "checkbox",
                        id: "accept-terms",
                        checked: accept_terms(),
                        onchange: move |e| accept_terms.set(e.checked()),
                    }
                    label { r#for: "accept-terms", class: "small",
                        {i18n::t("checkout.accept_terms")} " "
                        Link { to: i18n::url("/terms"), {i18n::t("footer.terms")} }
                        " · "
                        Link { to: i18n::url("/privacy"), {i18n::t("footer.privacy")} }
                    }
                }
                button {
                    class: "btn btn-primary btn-block",
                    style: "margin-top: 14px;",
                    disabled: placing() || items.is_empty(),
                    onclick: move |_| {
                        let em = email(); let n = name(); let ph = phone(); let st = street();
                        let c = city(); let co = country();
                        if em.trim().is_empty() {
                            form_error.set(Some(i18n::t("err.invalid_email").to_string()));
                            return;
                        }
                        if !accept_terms() {
                            form_error.set(Some(i18n::t("err.terms_required").to_string()));
                            return;
                        }
                        if [n.trim(), ph.trim(), st.trim(), c.trim(), co.trim()].iter().any(|v| v.is_empty()) {
                            form_error.set(Some(i18n::t("checkout.address_validation").to_string()));
                            return;
                        }
                        let addr = AddressSnapshot {
                            name: n.trim().to_string(),
                            phone: ph.trim().to_string(),
                            email: Some(em.trim().to_lowercase()),
                            street: st.trim().to_string(),
                            city: c.trim().to_string(),
                            country: co.trim().to_string(),
                        };
                        let buyer = if buyer_legal() {
                            let cc = buyer_country();
                            let missing = company().trim().is_empty()
                                || (cc == "BG" && eik().trim().is_empty())
                                || (cc != "BG" && vat_number().trim().is_empty());
                            if missing {
                                let key = if company().trim().is_empty() {
                                    "err.company_required"
                                } else if cc == "BG" {
                                    "err.eik_required"
                                } else {
                                    "err.vat_required"
                                };
                                form_error.set(Some(i18n::t(key).to_string()));
                                return;
                            }
                            Some(crate::models::BuyerInfo {
                                buyer_type: crate::models::BUYER_LEGAL.to_string(),
                                company_name: Some(company().trim().to_string()),
                                eik: if eik().trim().is_empty() {
                                    None
                                } else {
                                    Some(eik().trim().to_string())
                                },
                                vat_number: if vat_number().trim().is_empty() {
                                    None
                                } else {
                                    Some(vat_number().trim().to_string())
                                },
                                country: Some(cc),
                            })
                        } else {
                            Some(crate::models::BuyerInfo {
                                buyer_type: crate::models::BUYER_INDIVIDUAL.to_string(),
                                ..Default::default()
                            })
                        };
                        let lines: Vec<OrderLineReq> = cart_items()
                            .into_iter()
                            .map(|i| OrderLineReq { product_id: i.product_id, quantity: i.quantity, variant_id: i.variant_id.clone() })
                            .collect();
                        let code = preview().as_ref().map(|p| p.code.clone());
                        let token = crate::auth::sess_token();
                        placing.set(true);
                        conflict.set(false);
                        form_error.set(None);
                        spawn(async move {
                            match place_order(token, lines, code, Some(addr), buyer, accept_terms()).await {
                                Ok(order) => {
                                    placing.set(false);
                                    cart::clear_cart();
                                    // Guest checkout: сървърът е издал сесия за guest записа.
                                    if let Some(t) = order.guest_token.clone() {
                                        *crate::auth::SESSION_TOKEN.write() = Some(t);
                                    }
                                    // След поръчката — към страницата за плащане.
                                    nav.push(i18n::url(&format!("/checkout/payment/{}", order.id)));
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
