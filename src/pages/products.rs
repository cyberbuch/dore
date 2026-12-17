use crate::components::catalog::{Pagination, ProductCard};
use crate::components::common::{Alert, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::models::{FacetCount, ProductList, SearchSuggestion};
use crate::pages::catalog_api::{catalog_facets, list_products, search_suggest};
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

/// Потребителски вход в основни парични единици → стотинки („10,50“ → 1050).
fn price_to_cents(value: &str) -> Option<i64> {
    let t = value.trim().replace(',', ".");
    if t.is_empty() {
        return None;
    }
    t.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .map(|v| (v * 100.0).round() as i64)
}

#[cfg(feature = "web")]
fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 3 <= bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(byte) => {
                        out.push(byte);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(b'%');
                        i += 1;
                    }
                }
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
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
    let mut price_min = use_signal(String::new);
    let mut price_max = use_signal(String::new);
    let mut variant = use_signal(String::new);
    let mut search_focus = use_signal(|| false);
    let nav = use_navigator();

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
                        "pmin" => price_min.set(value),
                        "pmax" => price_max.set(value),
                        "var" => variant.set(value),
                        _ => {}
                    }
                }
            }
        }
    });

    // Обратно — промяната на филтрите обновява URL-то без ново зареждане.
    // Сигналите се четат ВЪТРЕ в closure-а — само така ефектът се повтаря
    // при промяна (иначе URL-то остава завинаги с първоначалните стойности).
    use_effect(move || {
        let q = name();
        let c = category_id();
        let s = sort();
        let p = page();
        let pmin = price_min();
        let pmax = price_max();
        let v = variant();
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
                if !pmin.trim().is_empty() {
                    parts.push(format!("pmin={}", percent_encode(pmin.trim())));
                }
                if !pmax.trim().is_empty() {
                    parts.push(format!("pmax={}", percent_encode(pmax.trim())));
                }
                if !v.trim().is_empty() {
                    parts.push(format!("var={}", percent_encode(v.trim())));
                }
                if p > 1 {
                    parts.push(format!("page={}", p));
                }
                let url = if parts.is_empty() {
                    i18n::url("/products")
                } else {
                    i18n::url(&format!("/products?{}", parts.join("&")))
                };
                let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&url));
            }
        }
    });

    // SSR: първоначалното зареждане е без зависимости — суспендира само на
    // сървъра (пълно съдържание за търсачките), а при хидратация клиентът
    // ползва сериализирания резултат без повторна заявка.
    let products_initial = use_server_future(move || {
        list_products(None, None, None, 1, 12, None, Some(false), None, None, None)
    })?;

    // Живите заявки са use_resource — не суспендират при refetch (иначе
    // DOM възлите се презаписват и полетата губят фокус по време на писане).
    // use_resource пази последния резултат и докато новият е на път.
    let products_live = use_resource(move || {
        let n = name();
        let c = category_id();
        let p = page();
        let s = sort();
        let pmin = price_min();
        let pmax = price_max();
        let v = variant();
        async move {
            let (order_by, order_desc) = parse_sort(&s);
            list_products(
                if n.trim().is_empty() { None } else { Some(n) },
                None,
                if c.trim().is_empty() { None } else { Some(c) },
                p,
                12,
                order_by,
                Some(order_desc),
                price_to_cents(&pmin),
                price_to_cents(&pmax),
                if v.trim().is_empty() { None } else { Some(v) },
            )
            .await
        }
    });

    let facets_initial =
        use_server_future(move || catalog_facets(None, None, None, None, None, None))?;
    let facets_live = use_resource(move || {
        let n = name();
        let c = category_id();
        let pmin = price_min();
        let pmax = price_max();
        let v = variant();
        async move {
            catalog_facets(
                if n.trim().is_empty() { None } else { Some(n) },
                None,
                if c.trim().is_empty() { None } else { Some(c) },
                price_to_cents(&pmin),
                price_to_cents(&pmax),
                if v.trim().is_empty() { None } else { Some(v) },
            )
            .await
        }
    });

    // Подсказки при търсене — само при 2+ символа; интерактивни, без SSR.
    let suggest = use_resource(move || {
        let n = name();
        async move {
            if n.trim().chars().count() < 2 {
                Ok(Vec::<SearchSuggestion>::new())
            } else {
                search_suggest(n).await
            }
        }
    });

    // Данни за показване: живият резултат е водещ, SSR зареждането —
    // докато той пристигне (клиентска навигация без кеш).
    let products_data: Option<&ProductList>;
    let mut products_err: Option<String> = None;
    let mut products_loading = false;
    let products_live_ref = products_live.read();
    let products_initial_ref = products_initial.read();
    match products_live_ref
        .as_ref()
        .or_else(|| products_initial_ref.as_ref())
    {
        Some(Ok(list)) => products_data = Some(list),
        Some(Err(e)) => {
            products_data = None;
            products_err = Some(tr(&e.to_string()));
        }
        None => {
            products_data = None;
            products_loading = true;
        }
    }

    let mut facet_cats: Vec<FacetCount> = Vec::new();
    let mut facet_vars: Vec<FacetCount> = Vec::new();
    let mut price_bounds: Option<(i64, i64)> = None;
    {
        let facets_live_ref = facets_live.read();
        let facets_initial_ref = facets_initial.read();
        if let Some(Ok(f)) = facets_live_ref
            .as_ref()
            .or_else(|| facets_initial_ref.as_ref())
        {
            facet_cats = f.categories.clone();
            facet_vars = f.variants.clone();
            if f.price_min_cents > 0 || f.price_max_cents > 0 {
                price_bounds = Some((f.price_min_cents, f.price_max_cents));
            }
        }
    }

    let mut suggestions: Vec<SearchSuggestion> = Vec::new();
    if search_focus() {
        if let Some(Ok(list)) = suggest.read().as_ref() {
            suggestions = list.clone();
        }
    }

    let has_filters = !name().trim().is_empty()
        || !category_id().is_empty()
        || !sort().is_empty()
        || !price_min().trim().is_empty()
        || !price_max().trim().is_empty()
        || !variant().is_empty();

    rsx! {
        div { class: "page-head",
            h1 { {i18n::t("catalog.title")} }
            if let Some(list) = products_data {
                p { class: "muted", {i18n::t("catalog.found")} ": " "{list.pagination.total}" }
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
                                price_min.set(String::new());
                                price_max.set(String::new());
                                variant.set(String::new());
                                page.set(1);
                            },
                            {i18n::t("catalog.clear")}
                        }
                    }
                }

                div { class: "form-group",
                    label { class: "label", {i18n::t("catalog.search")} }
                    div { class: "search-wrap",
                        input {
                            class: "input",
                            r#type: "text",
                            placeholder: i18n::t("catalog.search_ph"),
                            value: "{name}",
                            oninput: move |e| {
                                name.set(e.value());
                                page.set(1);
                            },
                            onfocus: move |_| search_focus.set(true),
                            onblur: move |_| search_focus.set(false),
                        }
                        if !suggestions.is_empty() {
                            div { class: "suggest-box",
                                for s in suggestions.iter() {
                                    {
                                        let code = s.code.clone();
                                        let label = s.name.clone();
                                        rsx! {
                                            button {
                                                class: "suggest-item",
                                                r#type: "button",
                                                // mousedown — преди blur да скрие падащия списък.
                                                onmousedown: move |_| {
                                                    nav.push(i18n::url(&format!("/products/{}", code)));
                                                },
                                                "{label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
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
                        for cat in facet_cats.iter() {
                            {
                                let id = cat.key.clone();
                                let cname = cat.label.clone();
                                let count = cat.count;
                                let active = category_id().as_str() == id.as_str();
                                rsx! {
                                    button {
                                        class: if active { "active" } else { "" },
                                        onclick: move |_| { category_id.set(id.clone()); page.set(1); },
                                        "{cname}"
                                        span { class: "muted small", " (" "{count}" ")" }
                                    }
                                }
                            }
                        }
                    }
                }

                div { class: "form-group",
                    label { class: "label", {i18n::t("catalog.price")} }
                    div { class: "price-row",
                        input {
                            class: "input",
                            r#type: "text",
                            inputmode: "decimal",
                            placeholder: i18n::t("catalog.price_from"),
                            value: "{price_min}",
                            oninput: move |e| {
                                price_min.set(e.value());
                                page.set(1);
                            },
                        }
                        input {
                            class: "input",
                            r#type: "text",
                            inputmode: "decimal",
                            placeholder: i18n::t("catalog.price_to"),
                            value: "{price_max}",
                            oninput: move |e| {
                                price_max.set(e.value());
                                page.set(1);
                            },
                        }
                    }
                    if let Some((lo, hi)) = price_bounds {
                        p { class: "muted small",
                            {crate::i18n::money(crate::models::from_cents(lo))}
                            " – "
                            {crate::i18n::money(crate::models::from_cents(hi))}
                        }
                    }
                }

                if !facet_vars.is_empty() {
                    div { class: "form-group",
                        label { class: "label", {i18n::t("catalog.variants")} }
                        div { class: "category-list",
                            button {
                                class: if variant().is_empty() { "active" } else { "" },
                                onclick: move |_| { variant.set(String::new()); page.set(1); },
                                {i18n::t("catalog.all_variants")}
                            }
                            for f in facet_vars.iter() {
                                {
                                    let key = f.key.clone();
                                    let label = f.label.clone();
                                    let count = f.count;
                                    let active = variant().as_str() == key.as_str();
                                    rsx! {
                                        button {
                                            class: if active { "active" } else { "" },
                                            onclick: move |_| { variant.set(key.clone()); page.set(1); },
                                            "{label}"
                                            span { class: "muted small", " (" "{count}" ")" }
                                        }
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
                if products_loading {
                    LoadingSpinner {}
                } else if let Some(err) = products_err {
                    Alert { message: err, alert_type: Some("danger".to_string()) }
                } else if let Some(list) = products_data {
                    if list.items.is_empty() {
                        div { class: "empty-state",
                            h3 { {i18n::t("catalog.empty_title")} }
                            p { class: "muted", {i18n::t("catalog.empty_text")} }
                        }
                    } else {
                        div { class: "product-grid",
                            for product in list.items.iter() {
                                ProductCard { product: product.clone() }
                            }
                        }
                        Pagination { page: page, total_pages: list.pagination.total_pages }
                    }
                }
            }
        }
    }
}

#[cfg(all(test, feature = "web"))]
mod tests {
    use super::*;

    #[test]
    fn percent_decode_handles_utf8_and_escapes() {
        assert_eq!(percent_decode("%D1%82%D0%B5%D1%81%D1%82"), "тест");
        assert_eq!(percent_decode("a+b%20c"), "a b c");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%ZZ"), "%ZZ");
    }
}
