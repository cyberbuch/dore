use crate::components::catalog::{ProductImage, StarRating, StockBadge};
use crate::components::common::Alert;
use crate::i18n::{self, tr};
use crate::pages::catalog_api::get_product;
use dioxus::prelude::*;

#[component]
pub fn ProductDetail(id: String) -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();
    let mut selected = use_signal(|| 0usize);
    let mut qty = use_signal(|| 1i64);
    // id идва като prop от маршрута; за да може футурата да се рестартира
    // при навигация към друг продукт, го мечем в сигнал.
    let mut route_id = use_signal(|| id.clone());
    use_effect(move || {
        route_id.set(id.clone());
    });

    let product = use_server_future(move || {
        let current = route_id();
        async move { get_product(current).await }
    })?;

    rsx! {
        div { class: "page-head",
            Link { to: "/products", class: "back-link", "← " {i18n::t("catalog.back")} }
        }

        match &*product.read() {
            None => rsx! { crate::components::common::LoadingSpinner {} },
            Some(Err(e)) => rsx! {
                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
            },
            Some(Ok(None)) => rsx! {
                div { class: "empty-state",
                    h3 { {i18n::t("catalog.not_found")} }
                    Link { to: "/products", class: "btn btn-primary", {i18n::t("catalog.back")} }
                }
            },
            Some(Ok(Some(p))) => {
                let images = p.images.clone();
                let locale = crate::i18n::locale();
                let name = p.name_for(locale).to_string();
                let code = p.code.clone();
                let description = p.description_for(locale).to_string();
                let gallery_main = images
                    .get(selected())
                    .cloned()
                    .or_else(|| images.first().cloned());
                let thumb_images = images.clone();
                let category_name = p.category.as_ref().map(|c| c.name.clone()).unwrap_or_default();
                let seo_title = p.seo_title(locale).unwrap_or(&p.name).to_string();
                let seo_desc = p
                    .seo_description(locale)
                    .map(|s| s.to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| {
                        let text = description.replace('\n', " ");
                        if text.chars().count() <= 160 {
                            text
                        } else {
                            text.chars().take(157).collect::<String>() + "…"
                        }
                    });
                let seo_kw = p.seo_keywords(locale).unwrap_or_default().to_string();
                let page_url = format!("https://doshop.sbs/products/{}", p.code);
                let available = crate::models::available_stock(p.stock_quantity, p.reserved_quantity);
                // JSON-LD за rich snippets в Google (Product + Offer + Rating).
                let json_ld = {
                    let rating = if p.review_count > 0 {
                        serde_json::json!({
                            "@type": "AggregateRating",
                            "ratingValue": p.avg_rating,
                            "reviewCount": p.review_count,
                        })
                    } else {
                        serde_json::Value::Null
                    };
                    let v = serde_json::json!({
                        "@context": "https://schema.org",
                        "@type": "Product",
                        "name": name,
                        "description": description,
                        "sku": code,
                        "image": images.first(),
                        "aggregateRating": rating,
                        "offers": {
                            "@type": "Offer",
                            "url": page_url,
                            "price": format!("{:.2}", p.price),
                            "priceCurrency": "EUR",
                            "availability": if available > 0 {
                                "https://schema.org/InStock"
                            } else {
                                "https://schema.org/OutOfStock"
                            },
                        }
                    });
                    // </ в JSON ще счупи script тага — екранираме.
                    serde_json::to_string(&v)
                        .unwrap_or_default()
                        .replace("</", "<\\/")
                };

                rsx! {
                    document::Title { "{seo_title} — DoShop" }
                    document::Meta { name: "description", content: seo_desc.clone() }
                    if !seo_kw.is_empty() {
                        document::Meta { name: "keywords", content: seo_kw.clone() }
                    }
                    document::Meta { property: "og:type", content: "product" }
                    document::Meta { property: "og:title", content: seo_title.clone() }
                    document::Meta { property: "og:description", content: seo_desc.clone() }
                    document::Meta { property: "og:url", content: page_url.clone() }
                    if let Some(image) = p.image() {
                        document::Meta { property: "og:image", content: image.to_string() }
                    }
                    document::Meta { property: "og:site_name", content: "DoShop" }
                    document::Meta { property: "og:locale", content: if locale == crate::i18n::Locale::Bg { "bg_BG".to_string() } else { "en_US".to_string() } }
                    document::Meta { name: "twitter:card", content: "summary_large_image" }
                    document::Meta { name: "twitter:title", content: seo_title.clone() }
                    document::Meta { name: "twitter:description", content: seo_desc.clone() }
                    script { r#type: "application/ld+json", dangerous_inner_html: "{json_ld}" }
                    div { class: "card product-detail",
                        div { class: "product-gallery",
                            div { class: "product-gallery-main",
                                match gallery_main {
                                    Some(src) => rsx! {
                                        img { src: "{src}", alt: "{name}" }
                                    },
                                    None => rsx! {
                                        ProductImage { images: vec![], name: name.clone(), class: "product-thumb-letter-lg" }
                                    },
                                }
                            }
                            if thumb_images.len() > 1 {
                                div { class: "product-thumbs",
                                    for (idx, img) in thumb_images.iter().enumerate() {
                                        button {
                                            class: if idx == selected() { "thumb active" } else { "thumb" },
                                            onclick: move |_| selected.set(idx),
                                            img { src: "{img}", alt: "{name}" }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "product-info",
                            if !category_name.is_empty() {
                                span { class: "product-category", "{category_name}" }
                            }
                            div { class: "product-title-row",
                                h1 { "{name}" }
                                if crate::auth::CURRENT_USER.peek().is_some() {
                                    crate::components::catalog::WishlistHeart { product_id: p.id.clone() }
                                }
                            }
                            div { class: "product-rating",
                                StarRating { rating: p.avg_rating, size: 18 }
                                span { class: "muted small",
                                    "{p.avg_rating:.1} (" "{p.review_count}" " " {i18n::t("catalog.reviews_unit")} ")"
                                }
                            }
                            div { class: "product-price-lg", "{i18n::money(p.price)}" }
                            p { class: "product-description",
                                if description.trim().is_empty() {
                                    {i18n::t("catalog.no_description")}
                                } else {
                                    "{description}"
                                }
                            }
                            div { class: "product-meta",
                                StockBadge { stock_quantity: p.stock_quantity, reserved_quantity: p.reserved_quantity, show_count: true }
                                span { class: "muted small", "SKU: " "{code}" }
                            }
                            {
                                let available = crate::models::available_stock(p.stock_quantity, p.reserved_quantity);
                                let pid = p.id.clone();
                                let pname = name.clone();
                                let pprice = p.price;
                                let pimages = images.clone();
                                let pstock = p.stock_quantity;
                                rsx! {
                                    div { class: "product-buy",
                                        div { class: "qty-control",
                                            button {
                                                class: "icon-btn",
                                                disabled: qty() <= 1,
                                                onclick: move |_| qty.set((qty() - 1).max(1)),
                                                "−"
                                            }
                                            span { class: "qty-value", "{qty()}" }
                                            button {
                                                class: "icon-btn",
                                                disabled: available == 0 || qty() >= available,
                                                onclick: move |_| qty.set((qty() + 1).min(available.max(1))),
                                                "+"
                                            }
                                        }
                                        button {
                                            class: "btn btn-primary",
                                            disabled: available == 0,
                                            onclick: move |_| {
                                                crate::cart::add_to_cart(
                                                    pid.clone(), pname.clone(), pprice,
                                                    pimages.clone(), pstock, qty(),
                                                );
                                            },
                                            {i18n::t("catalog.add")}
                                        }
                                    }
                                }
                            }
                        }
                    }

                    {
                        // Етикет/спецификация, извлечена от AI (снимка/PDF) или
                        // въведена ръчно — показваме я на клиента, не само в админ.
                        let label_text = p
                            .label_data
                            .as_deref()
                            .and_then(|j| serde_json::from_str::<serde_json::Value>(j).ok())
                            .map(|v| {
                                crate::models::label_as_text(
                                    &v,
                                    if locale == crate::i18n::Locale::Bg { "bg" } else { "en" },
                                )
                            })
                            .filter(|t| !t.trim().is_empty());
                        rsx! {
                            if let Some(text) = label_text {
                                div { class: "card", style: "margin-top: 26px;",
                                    h2 { {i18n::t("product.label_title")} }
                                    pre { style: "white-space: pre-wrap; font-family: inherit; margin: 0;",
                                        "{text}"
                                    }
                                }
                            }
                        }
                    }

                    div { style: "margin-top: 26px;",
                        crate::components::reviews::ReviewsSection { product_id: p.id.clone() }
                    }
                }
            }
        }
    }
}
