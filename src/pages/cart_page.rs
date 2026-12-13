use crate::cart::{self, cart_items};
use crate::components::common::Button;
use crate::i18n;
use crate::models::{shipping_cents, CartItem, FREE_SHIPPING_OVER_CENTS};
use dioxus::prelude::*;

#[component]
pub fn CartPage() -> Element {
    i18n::subscribe();
    let items = cart_items();
    let subtotal = cart::subtotal_cents();

    if items.is_empty() {
        return rsx! {
            div { class: "empty-state",
                h2 { {i18n::t("cart.empty_title")} }
                p { class: "muted", {i18n::t("cart.empty_text")} }
                Link { to: "/products", class: "btn btn-primary", {i18n::t("cart.browse")} }
            }
        };
    }

    let item_word = if items.len() == 1 {
        i18n::t("cart.item")
    } else {
        i18n::t("cart.items_unit")
    };
    let shipping = shipping_cents(subtotal);
    let total = subtotal + shipping;

    rsx! {
        div { class: "page-head",
            h1 { {i18n::t("cart.title")} " (" "{items.len()}" " " "{item_word}" ")" }
        }

        div { class: "cart-layout",
            div { class: "cart-lines",
                for item in items.iter() {
                    CartLineRow { item: item.clone() }
                }
            }

            aside { class: "card cart-summary",
                h2 { class: "card-title", {i18n::t("checkout.summary")} }
                div { class: "summary-row",
                    span { class: "muted", {i18n::t("cart.subtotal")} }
                    span { "{i18n::money(crate::models::from_cents(subtotal))}" }
                }
                div { class: "summary-row",
                    span { class: "muted", {i18n::t("cart.shipping")} }
                    span { if shipping == 0 { {i18n::t("cart.shipping_free")} } else { "{i18n::money(crate::models::from_cents(shipping))}" } }
                }
                div { class: "summary-row summary-total",
                    span { {i18n::t("cart.total")} }
                    span { "{i18n::money(crate::models::from_cents(total))}" }
                }
                if shipping > 0 {
                    div { class: "hint panel", style: "margin-top: 10px;",
                        {i18n::t("cart.free_hint").replace("{amount}", &i18n::money(crate::models::from_cents(FREE_SHIPPING_OVER_CENTS - subtotal)))}
                    }
                }
                Link { to: "/checkout", class: "btn btn-primary btn-block", style: "margin-top: 14px;",
                    {i18n::t("cart.checkout")} " →" }
                Link { to: "/products", class: "btn btn-ghost btn-block", style: "margin-top: 8px;",
                    {i18n::t("cart.continue")} }
            }
        }
    }
}

#[component]
fn CartLineRow(item: CartItem) -> Element {
    i18n::subscribe();
    let line_total = crate::models::to_cents(item.price) * item.quantity.max(0);

    rsx! {
        div { class: "cart-line card",
            div { class: "cart-line-thumb",
                if let Some(img) = item.images.first() {
                    img { src: "{img}", alt: "{item.name}" }
                } else {
                    span { class: "product-thumb-letter", "{initial(&item.name)}" }
                }
            }
            div { class: "cart-line-info",
                Link { to: "/products/{item.product_code}", class: "cart-line-name", "{item.name}" }
                div { class: "muted small",
                    {i18n::money(item.price)} " " {i18n::t("cart.each")}
                    if let Some(vn) = &item.variant_name {
                        " · " span { class: "badge badge-info", "{vn}" }
                    }
                }
                div { class: "qty-control qty-control-sm",
                    button {
                        class: "icon-btn",
                        onclick: {
                            let pid = item.product_id.clone();
                            let vid = item.variant_id.clone();
                            move |_| cart::set_quantity(&pid, vid.as_deref(), item.quantity - 1)
                        },
                        "−"
                    }
                    span { class: "qty-value", "{item.quantity}" }
                    button {
                        class: "icon-btn",
                        onclick: {
                            let pid = item.product_id.clone();
                            let vid = item.variant_id.clone();
                            move |_| cart::set_quantity(&pid, vid.as_deref(), item.quantity + 1)
                        },
                        "+"
                    }
                }
            }
            div { class: "cart-line-right",
                div { class: "cart-line-total", "{i18n::money(crate::models::from_cents(line_total))}" }
                button {
                    class: "btn btn-ghost btn-sm",
                    onclick: {
                        let pid = item.product_id.clone();
                        let vid = item.variant_id.clone();
                        move |_| cart::remove(&pid, vid.as_deref())
                    },
                    {i18n::t("cart.remove")}
                }
            }
        }
    }
}

fn initial(name: &str) -> String {
    name.chars().next().unwrap_or('?').to_uppercase().collect()
}
