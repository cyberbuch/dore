use crate::i18n;
use crate::models::{available_stock, Product, LOW_STOCK_THRESHOLD};
use dioxus::prelude::*;

#[component]
pub fn StockBadge(stock_quantity: i64, reserved_quantity: i64, #[props(default = false)] show_count: bool) -> Element {
    i18n::subscribe();
    let available = available_stock(stock_quantity, reserved_quantity);

    let (class, text) = if available == 0 {
        ("badge badge-danger", i18n::t("catalog.stock.out"))
    } else if available <= LOW_STOCK_THRESHOLD {
        let base = i18n::t("catalog.stock.low");
        let text = if show_count {
            format!("{} — {}", base, available)
        } else {
            base.to_string()
        };
        return rsx! { span { class: "badge badge-warning", "{text}" } };
    } else {
        let text = if show_count {
            format!("{} — {}", i18n::t("catalog.stock.in"), available)
        } else {
            i18n::t("catalog.stock.in").to_string()
        };
        return rsx! { span { class: "badge badge-success", "{text}" } };
    };

    rsx! { span { class: "{class}", "{text}" } }
}

#[component]
pub fn StarRating(rating: f64, #[props(default = 16)] size: u32) -> Element {
    let full = rating.round() as i64;
    rsx! {
        span { class: "stars", title: "{rating:.1}",
            for i in 1..=5 {
                svg {
                    width: "{size}",
                    height: "{size}",
                    view_box: "0 0 24 24",
                    fill: if i <= full { "var(--warning)" } else { "var(--border)" },
                    path { d: "M12 17.27L18.18 21l-1.64-7.03L22 9.24l-7.19-.61L12 2 9.19 8.63 2 9.24l5.46 4.73L5.82 21z" }
                }
            }
        }
    }
}

/// Пагинация със страници и многоточие, както в оригинала.
#[component]
pub fn Pagination(page: Signal<i64>, total_pages: i64) -> Element {
    if total_pages <= 1 {
        return rsx! {};
    }

    let current = page();
    let visible: Vec<i64> = (1..=total_pages)
        .filter(|p| *p == 1 || *p == total_pages || (*p >= current - 2 && *p <= current + 2))
        .collect();

    rsx! {
        div { class: "pagination",
            button {
                class: "page-btn",
                disabled: current <= 1,
                onclick: move |_| page.set(current - 1),
                "‹"
            }
            {visible.iter().enumerate().map(|(idx, p)| {
                let prev = if idx > 0 { Some(visible[idx - 1]) } else { None };
                let gap = prev.map(|pv| p - pv > 1).unwrap_or(false);
                let is_current = *p == current;
                let target = *p;
                rsx! {
                    if gap {
                        span { class: "page-gap", "…" }
                    }
                    button {
                        class: if is_current { "page-btn active" } else { "page-btn" },
                        onclick: move |_| page.set(target),
                        "{target}"
                    }
                }
            })}
            button {
                class: "page-btn",
                disabled: current >= total_pages,
                onclick: move |_| page.set(current + 1),
                "›"
            }
        }
    }
}

#[component]
pub fn ProductImage(images: Vec<String>, name: String, #[props(default = "")] class: &'static str) -> Element {
    match images.first() {
        Some(src) => rsx! {
            img { class: "{class}", src: "{src}", alt: "{name}" }
        },
        None => {
            let initial = name.chars().next().unwrap_or('?').to_uppercase().collect::<String>();
            rsx! {
                div { class: "product-thumb-phantom {class}",
                    span { class: "product-thumb-letter", "{initial}" }
                }
            }
        }
    }
}

/// Сърце за желани продукти. Показва се само на влезнати потребители.
#[component]
pub fn WishlistHeart(product_id: String) -> Element {
    i18n::subscribe();
    let ids = crate::pages::account_api::WISHLIST_IDS.read().clone();
    let active = ids.iter().any(|p| p == &product_id);
    let card_pid = product_id.clone();

    rsx! {
        button {
            class: if active { "wish-heart active" } else { "wish-heart" },
            title: i18n::t("wishlist.toggle"),
            onclick: {
                let card_pid = card_pid.clone();
                move |e| {
                    e.stop_propagation();
                    if crate::auth::CURRENT_USER.peek().is_none() {
                        return;
                    }
                    let token = crate::auth::sess_token();
                    let pid = card_pid.clone();
                    let update_pid = card_pid.clone();
                    spawn(async move {
                        if let Ok(now_in) = crate::pages::account_api::toggle_wishlist(token, pid).await {
                            let mut ids = crate::pages::account_api::WISHLIST_IDS.read().clone();
                            if now_in {
                                ids.push(update_pid.clone());
                            } else {
                                ids.retain(|p| p != &update_pid);
                            }
                            *crate::pages::account_api::WISHLIST_IDS.write() = ids;
                        }
                    });
                }
            },
            svg {
                width: "16", height: "16", view_box: "0 0 24 24",
                fill: if active { "currentColor" } else { "none" },
                stroke: "currentColor", stroke_width: "2",
                stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z" }
            }
        }
    }
}

#[component]
pub fn ProductCard(product: Product) -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();
    let category_name = product
        .category
        .as_ref()
        .map(|c| c.name.clone())
        .unwrap_or_default();

    let available = available_stock(product.stock_quantity, product.reserved_quantity);
    let pid = product.id.clone();
    let pcode = product.code.clone();
    let locale = crate::i18n::locale();
    let pname = product.name_for(locale).to_string();
    let pprice = product.price;
    let pimages = product.images.clone();
    let pstock = product.stock_quantity;

    rsx! {
        // Външният контейнер не е Link — бутонът „В количката“ не трябва да
        // заличава навигация към продукта.
        div { class: "product-card",
            Link { to: i18n::url(&format!("/products/{}", product.code)), class: "product-thumb",
                ProductImage { images: product.images.clone(), name: product.name_for(locale).to_string() }
                div { class: "product-thumb-badges",
                    StockBadge { stock_quantity: product.stock_quantity, reserved_quantity: product.reserved_quantity }
                }
            }
            if crate::auth::CURRENT_USER.peek().is_some() {
                WishlistHeart { product_id: product.id.clone() }
            }
            div { class: "product-body",
                if !category_name.is_empty() {
                    Link { to: i18n::url("/products"), class: "product-category", "{category_name}" }
                }
                Link { to: i18n::url(&format!("/products/{}", product.code)), class: "product-name-link",
                    h3 { class: "product-name", "{product.name_for(locale)}" }
                }
                div { class: "product-rating",
                    StarRating { rating: product.avg_rating }
                    span { class: "muted small", "({product.review_count})" }
                }
                div { class: "product-price", "{i18n::money(product.price)}" }
                button {
                    class: "btn btn-primary btn-sm product-add",
                    disabled: available == 0,
                    onclick: move |_| {
                        crate::cart::add_to_cart(pid.clone(), pcode.clone(), pname.clone(), pprice, pimages.clone(), pstock, 1, None, None);
                    },
                    {i18n::t("catalog.add")}
                }
            }
        }
    }
}
