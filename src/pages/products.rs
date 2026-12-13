use crate::components::catalog::{Pagination, ProductCard};
use crate::components::common::{Alert, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::pages::catalog_api::{list_categories, list_products};
use dioxus::prelude::*;

fn parse_sort(sort: &str) -> (Option<String>, bool) {
    let mut parts = sort.split(':');
    let field = parts.next().unwrap_or("");
    let dir = parts.next().unwrap_or("asc");
    if field.is_empty() {
        (None, false)
    } else {
        (Some(field.to_string()), dir == "desc")
    }
}

#[cfg(feature = "web")]
fn percent_decode(value: &str) -> String {
    value
        .split('%')
        .enumerate()
        .map(|(i, part)| {
            if i == 0 {
                return part.replace('+', " ");
            }
            let (hex, rest) = part.split_at(part.len().min(2));
            match u8::from_str_radix(hex, 16) {
                Ok(byte) => format!("{}{}", byte as char, rest),
                Err(_) => format!("%{}", part),
            }
        })
        .collect()
}

#[cfg(feature = "web")]
fn percent_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

/// Чете филтрите от URL query-то — споделените линкове запазват състояние.
#[cfg(feature = "web")]
fn read_query(search: &str) -> Vec<(String, String)> {
    search
        .trim_start_matches('?')
        .split('&')
        .filter(|pair| !pair.is_empty())
        .filter_map(|pair| {
            let (k, v) = pair.split_once('=')?;
            Some((percent_decode(k), percent_decode(v)))
        })
        .collect()
}

#[component]
pub fn Products() -> Element {
    i18n::subscribe();

    let mut name = use_signal(String::new);
    let mut category_id = use_signal(String::new);
    let mut page = use_signal(|| 1i64);
    let mut sort = use_signal(String::new);

    // Зареждане на филтрите от URL query-то (споделяеми линкове).
    use_effect(move || {
        #[cfg(feature = "web")]
        if let Some(w) = web_sys::window() {
            if let Ok(search) = w.location().search() {
                for (key, value) in read_query(&search) {
                    match key.as_str() {
                        "q" => name.set(value),
                        "cat" => category_id.set(value),
                        "sort" => sort.set(value),
                        "page" => page.set(value.parse().unwrap_or(1)),
                        _ => {}
                    }
                }
            }
        }
    });

    // Обратно — промяната на филтрите обновява URL-то без ново зареждане.
    {
        let q = name();
        let c = category_id();
        let s = sort();
        let p = page();
        use_effect(move || {
            #[cfg(feature = "web")]
            if let Some(w) = web_sys::window() {
                if let Ok(history) = w.history() {
                    let mut parts: Vec<String> = Vec::new();
                    if !q.trim().is_empty() {
                        parts.push(format!("q={}", percent_encode(q.trim())));
                    }
                    if !c.trim().is_empty() {
                        parts.push(format!("cat={}", percent_encode(c.trim())));
                    }
                    if !s.trim().is_empty() {
                        parts.push(format!("sort={}", percent_encode(s.trim())));
                    }
                    if p > 1 {
                        parts.push(format!("page={}", p));
                    }
                    let url = if parts.is_empty() {
                        "/products".to_string()
                    } else {
                        format!("/products?{}", parts.join("&"))
                    };
                    let _ = history.replace_state_with_url(
                        &wasm_bindgen::JsValue::NULL,
                        "",
                        Some(&url),
                    );
                }
            }
        });
    }

    // Сигналът се дефинира в самата футура, за да може тя да се рестартира
    // при промяна на който и да е филтър.
    let name_sig = name;
    let category_sig = category_id;
    let page_sig = page;
    let sort_sig = sort;

    // Зависимостите се четат СИНХРОННО в обхващащата функция — Dioxus следи
    // само тях, не четенето вътре в async блока.
    let products = use_server_future(move || {
        let n = name_sig();
        let c = category_sig();
        let p = page_sig();
        let s = sort_sig();
        async move {
            let (order_by, order_desc) = parse_sort(&s);
            let name_opt = if n.trim().is_empty() { None } else { Some(n) };
            let cat_opt = if c.trim().is_empty() { None } else { Some(c) };
            list_products(name_opt, None, cat_opt, p, 12, order_by, Some(order_desc)).await
        }
    })?;

    let categories = use_server_future(move || async move { list_categories().await })?;

    let total = match &*products.read() {
        Some(Ok(list)) => Some(list.pagination.total),
        _ => None,
    };

    let has_filters =
        !name().trim().is_empty() || !category_id().is_empty() || !sort().is_empty();

    let mut category_items: Vec<crate::models::Category> = Vec::new();
    let mut categories_error: Option<String> = None;
    match &*categories.read() {
        Some(Ok(cats)) => category_items = cats.clone(),
        Some(Err(e)) => categories_error = Some(tr(&e.to_string())),
        None => {}
    }

    rsx! {
        div { class: "page-head",
            h1 { {i18n::t("catalog.title")} }
            if let Some(total) = total {
                p { class: "muted", {i18n::t("catalog.found")} ": " "{total}" }
            }
        }

        div { class: "catalog-layout",
            aside { class: "filters",
                div { class: "filters-head",
                    h2 { {i18n::t("catalog.filters")} }
                    if has_filters {
                        button {
                            class: "btn btn-ghost btn-sm",
                            onclick: move |_| {
                                name.set(String::new());
                                category_id.set(String::new());
                                sort.set(String::new());
                                page.set(1);
                            },
                            {i18n::t("catalog.clear")}
                        }
                    }
                }

                div { class: "form-group",
                    label { class: "label", {i18n::t("catalog.search")} }
                    input {
                        class: "input",
                        r#type: "text",
                        placeholder: i18n::t("catalog.search_ph"),
                        value: "{name}",
                        oninput: move |e| {
                            name.set(e.value());
                            page.set(1);
                        },
                    }
                }

                div { class: "form-group",
                    label { class: "label", {i18n::t("catalog.category")} }
                    div { class: "category-list",
                        button {
                            class: if category_id().is_empty() { "active" } else { "" },
                            onclick: move |_| { category_id.set(String::new()); page.set(1); },
                            {i18n::t("catalog.all_categories")}
                        }
                        if let Some(err) = categories_error {
                            span { class: "muted small", "{err}" }
                        }
                        for cat in category_items.iter() {
                            {
                                let id = cat.id.clone();
                                let cname = cat.name.clone();
                                let active = category_id().as_str() == id.as_str();
                                rsx! {
                                    button {
                                        class: if active { "active" } else { "" },
                                        onclick: move |_| { category_id.set(id.clone()); page.set(1); },
                                        "{cname}"
                                    }
                                }
                            }
                        }
                    }
                }

                div { class: "form-group",
                    label { class: "label", {i18n::t("catalog.sort")} }
                    select {
                        class: "input",
                        value: "{sort}",
                        onchange: move |e| {
                            sort.set(e.value());
                            page.set(1);
                        },
                        option { value: "", {i18n::t("catalog.sort_default")} }
                        option { value: "price:asc", {i18n::t("catalog.sort_price_asc")} }
                        option { value: "price:desc", {i18n::t("catalog.sort_price_desc")} }
                        option { value: "created_at:desc", {i18n::t("catalog.sort_newest")} }
                        option { value: "name:asc", {i18n::t("catalog.sort_name_asc")} }
                        option { value: "name:desc", {i18n::t("catalog.sort_name_desc")} }
                    }
                }
            }

            section { class: "catalog-results",
                match &*products.read() {
                    None => rsx! { LoadingSpinner {} },
                    Some(Err(e)) => rsx! {
                        Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
                    },
                    Some(Ok(list)) => {
                        let total_pages = list.pagination.total_pages;
                        if list.items.is_empty() {
                            rsx! {
                                div { class: "empty-state",
                                    h3 { {i18n::t("catalog.empty_title")} }
                                    p { class: "muted", {i18n::t("catalog.empty_text")} }
                                }
                            }
                        } else {
                            rsx! {
                                div { class: "product-grid",
                                    for product in list.items.iter() {
                                        ProductCard { product: product.clone() }
                                    }
                                }
                                Pagination { page: page, total_pages: total_pages }
                            }
                        }
                    }
                }
            }
        }
    }
}
