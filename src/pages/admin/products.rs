use crate::components::common::{Alert, Button, ConfirmModal, Modal};
use crate::components::catalog::Pagination;
use crate::i18n::{self, tr};
use crate::models::{Category, Product, ROLE_ADMIN};
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::{
    add_product_stock, admin_list_products, ai_generate_seo, ai_translate_product,
    admin_bulk_delete_products, admin_bulk_set_products_active, admin_export_products_csv,
    admin_import_products_csv, ai_extract_label, delete_product, list_variants, save_product,
    upload_product_image, ProductSettings,
};
use crate::pages::catalog_api::list_categories;
use crate::pages::seller_api::admin_list_sellers;
use dioxus::prelude::*;

#[component]
pub fn AdminProducts() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if !user.as_ref().map(|u| crate::models::has_perm(&u.role, "catalog")).unwrap_or(false) {
        return rsx! {
            div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } }
        };
    }

    let mut tick = use_signal(|| 0i32);
    let mut page = use_signal(|| 1i64);
    let mut editing = use_signal(|| None::<Product>);
    let mut modal_open = use_signal(|| false);
    let mut delete_id = use_signal(|| None::<String>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    // Форма
    let mut f_name = use_signal(String::new);
    let mut f_code = use_signal(String::new);
    let mut f_desc = use_signal(String::new);
    let mut f_price = use_signal(String::new);
    let mut f_stock = use_signal(|| "0".to_string());
    let mut f_images = use_signal(Vec::<String>::new);
    let mut uploading = use_signal(|| false);
    let mut f_category = use_signal(String::new);
    let mut f_seller = use_signal(String::new);
    let mut f_active = use_signal(|| true);
    // AI: превод и SEO
    let mut f_name_en = use_signal(String::new);
    let mut f_desc_en = use_signal(String::new);
    let mut f_seo_title_bg = use_signal(String::new);
    let mut f_seo_title_en = use_signal(String::new);
    let mut f_seo_desc_bg = use_signal(String::new);
    let mut f_seo_desc_en = use_signal(String::new);
    let mut f_seo_kw_bg = use_signal(String::new);
    let mut f_seo_kw_en = use_signal(String::new);
    let mut ai_busy = use_signal(|| false);
    let mut ai_info = use_signal(String::new);
    #[derive(Clone, Default)]
    struct VariantRow {
        id: String,
        name: String,
        sku: String,
        price: String,
        stock: String,
    }
    let mut f_variants = use_signal(Vec::<VariantRow>::new);
    let mut selected = use_signal(Vec::<String>::new);
    let mut bulk_busy = use_signal(|| false);
    let mut csv_info = use_signal(|| None::<String>);
    let mut f_label_kind = use_signal(|| "food".to_string());
    let mut f_label_lang = use_signal(|| "bg".to_string());
    let mut f_label_json = use_signal(String::new);

    let current_page = page();
    let products = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { admin_list_products(token, current_page, 10).await }
    })?;

    let categories = use_server_future(move || async move { list_categories().await })?;
    let cats = match &*categories.read() {
        Some(Ok(c)) => c.clone(),
        _ => vec![],
    };
    // Продавачи (marketplace) за падащото меню — само админът ги вижда.
    let sellers = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { admin_list_sellers(token).await }
    })?;
    let seller_list: Vec<(String, String)> = match &*sellers.read() {
        Some(Ok(list)) => list
            .iter()
            .map(|s| (s.seller.id.clone(), s.seller.name.clone()))
            .collect(),
        _ => vec![],
    };

    rsx! {
        AdminNav {}
        div { class: "page-head",
            h1 { {i18n::t("admin.products.title")} }
        }

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }

        div { class: "toolbar",
            button {
                class: "btn btn-primary",
                onclick: move |_| {
                    f_name.set(String::new()); f_code.set(String::new());
                    f_desc.set(String::new()); f_price.set(String::new());
                    f_stock.set("0".into()); f_images.set(Vec::new());
                    f_name_en.set(String::new()); f_desc_en.set(String::new());
                    f_seo_title_bg.set(String::new()); f_seo_title_en.set(String::new());
                    f_seo_desc_bg.set(String::new()); f_seo_desc_en.set(String::new());
                    f_seo_kw_bg.set(String::new()); f_seo_kw_en.set(String::new());
                    f_label_json.set(String::new());
                    f_category.set(String::new()); f_seller.set(String::new()); f_active.set(true);
                    f_variants.set(Vec::new());
                    editing.set(None); modal_open.set(true);
                },
                {i18n::t("admin.new")}
            }
            button {
                class: "btn btn-secondary",
                onclick: move |_| {
                    let token = crate::auth::sess_token();
                    spawn(async move {
                        match admin_export_products_csv(token).await {
                            Ok(csv) => crate::download::download_bytes("doshop-products.csv", csv.as_bytes()),
                            Err(e) => error.set(Some(tr(&e.to_string()))),
                        }
                    });
                },
                {i18n::t("admin.products.export_csv")}
            }
            button {
                class: "btn btn-secondary",
                onclick: move |_| {
                    #[cfg(feature = "web")]
                    {
                        use wasm_bindgen::JsCast;
                        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                            if let Some(el) = doc.get_element_by_id("csv-import-input") {
                                if let Ok(input) = el.dyn_into::<web_sys::HtmlInputElement>() {
                                    input.click();
                                }
                            }
                        }
                    }
                },
                {i18n::t("admin.products.import_csv")}
            }
            input {
                r#type: "file",
                id: "csv-import-input",
                accept: ".csv,text/csv",
                style: "display: none;",
                onchange: move |evt: FormEvent| {
                    let Some(file) = evt.files().into_iter().next() else { return };
                    spawn(async move {
                        match file.read_string().await {
                            Ok(text) => {
                                let token = crate::auth::sess_token();
                                match admin_import_products_csv(token, text).await {
                                    Ok(rep) => {
                                        csv_info.set(Some(format!("{}: {} / {}: {} / {}: {}",
                                            i18n::t("admin.products.csv_created"), rep.created,
                                            i18n::t("admin.products.csv_updated"), rep.updated,
                                            i18n::t("admin.products.csv_errors"), rep.errors.len())));
                                        if !rep.errors.is_empty() {
                                            error.set(Some(rep.errors.join("; ")));
                                        }
                                        tick += 1;
                                    }
                                    Err(e) => error.set(Some(tr(&e.to_string()))),
                                }
                            }
                            Err(_) => error.set(Some(i18n::t("err.generic").to_string())),
                        }
                    });
                },
            }
            if !selected().is_empty() {
                span { class: "muted small", "{selected().len()} " {i18n::t("admin.products.selected")} }
                button {
                    class: "btn btn-secondary btn-sm",
                    disabled: bulk_busy(),
                    onclick: move |_| {
                        let ids = selected();
                        let token = crate::auth::sess_token();
                        bulk_busy.set(true);
                        spawn(async move {
                            match admin_bulk_set_products_active(token, ids, true).await {
                                Ok(_) => { selected.set(Vec::new()); tick += 1; }
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                            bulk_busy.set(false);
                        });
                    },
                    {i18n::t("admin.products.bulk_activate")}
                }
                button {
                    class: "btn btn-secondary btn-sm",
                    disabled: bulk_busy(),
                    onclick: move |_| {
                        let ids = selected();
                        let token = crate::auth::sess_token();
                        bulk_busy.set(true);
                        spawn(async move {
                            match admin_bulk_set_products_active(token, ids, false).await {
                                Ok(_) => { selected.set(Vec::new()); tick += 1; }
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                            bulk_busy.set(false);
                        });
                    },
                    {i18n::t("admin.products.bulk_deactivate")}
                }
                button {
                    class: "btn btn-danger btn-sm",
                    disabled: bulk_busy(),
                    onclick: move |_| {
                        let ids = selected();
                        let token = crate::auth::sess_token();
                        bulk_busy.set(true);
                        spawn(async move {
                            match admin_bulk_delete_products(token, ids).await {
                                Ok(_) => { selected.set(Vec::new()); tick += 1; }
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                            bulk_busy.set(false);
                        });
                    },
                    {i18n::t("admin.products.bulk_delete")}
                }
            }
        }
        if let Some(info) = csv_info() {
            p { class: "alert alert-success", "{info}" }
        }

        match &*products.read() {
            None => rsx! { crate::components::common::LoadingSpinner {} },
            Some(Err(e)) => rsx! {
                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
            },
            Some(Ok(list)) => {
                let total_pages = list.pagination.total_pages;
                let rows = list.items.clone();
                let header_rows = rows.clone();
                rsx! {
                    div { class: "card table-wrap",
                        table { class: "table",
                            thead {
                                tr {
                                    th {
                                        input {
                                            r#type: "checkbox",
                                            checked: !header_rows.is_empty() && header_rows.iter().all(|p| selected().contains(&p.id)),
                                            onchange: move |e| {
                                                let mut sel = selected();
                                                if e.checked() {
                                                    for p in header_rows.iter() { if !sel.contains(&p.id) { sel.push(p.id.clone()); } }
                                                } else {
                                                    sel.retain(|id| !header_rows.iter().any(|p| &p.id == id));
                                                }
                                                selected.set(sel);
                                            },
                                        }
                                    }
                                    th { {i18n::t("admin.products.name")} }
                                    th { {i18n::t("admin.products.code")} }
                                    th { {i18n::t("admin.products.price")} }
                                    th { {i18n::t("admin.products.stock")} }
                                    th { {i18n::t("admin.products.category")} }
                                    th { {i18n::t("admin.products.active")} }
                                    th { "" }
                                }
                            }
                            tbody {
                                for p in rows.iter() {
                                    { let row_id = p.id.clone(); rsx! {
                                    tr {
                                        td {
                                            input {
                                                r#type: "checkbox",
                                                checked: selected().contains(&row_id),
                                                onchange: move |e| {
                                                    let mut sel = selected();
                                                    if e.checked() { if !sel.contains(&row_id) { sel.push(row_id.clone()); } }
                                                    else { sel.retain(|x| x != &row_id); }
                                                    selected.set(sel);
                                                },
                                            }
                                        }
                                        td {
                                            div { style: "display: flex; align-items: center; gap: 10px;",
                                                img {
                                                    class: "admin-thumb",
                                                    src: p.image().unwrap_or_default(),
                                                    alt: "{p.name}"
                                                }
                                                span { "{p.name}" }
                                            }
                                        }
                                        td { class: "muted", "{p.code}" }
                                        td { "{crate::i18n::money(p.price)}" }
                                        td { "{p.stock_quantity - p.reserved_quantity}" }
                                        td { class: "muted", "{p.category.as_ref().map(|c| c.name.clone()).unwrap_or_default()}" }
                                        td {
                                            if p.active {
                                                span { class: "badge badge-success", {i18n::t("common.yes")} }
                                            } else {
                                                span { class: "badge badge-danger", {i18n::t("common.no")} }
                                            }
                                        }
                                        td {
                                            div { style: "display: flex; gap: 6px; justify-content: flex-end;",
                                                button {
                                                    class: "btn btn-secondary btn-sm",
                                                    onclick: {
                                                        let id = p.id.clone();
                                                        move |_| {
                                                            let token = crate::auth::sess_token();
                                                            let pid = id.clone();
                                                            spawn(async move { let _ = add_product_stock(token, pid, 10).await; tick += 1; });
                                                        }
                                                    },
                                                    "+10"
                                                }
                                                button {
                                                    class: "btn btn-ghost btn-sm",
                                                    onclick: {
                                                        let prod = p.clone();
                                                        move |_| {
                                                            f_name.set(prod.name.clone());
                                                            f_code.set(prod.code.clone());
                                                            f_desc.set(prod.description.clone());
                                                            f_price.set(format!("{}", prod.price));
                                                            f_stock.set(prod.stock_quantity.to_string());
                                                            f_images.set(prod.images.clone());
                                                            f_name_en.set(prod.name_en.clone().unwrap_or_default());
                                                            f_desc_en.set(prod.description_en.clone().unwrap_or_default());
                                                            f_seo_title_bg.set(prod.seo_title_bg.clone().unwrap_or_default());
                                                            f_seo_title_en.set(prod.seo_title_en.clone().unwrap_or_default());
                                                            f_seo_desc_bg.set(prod.seo_desc_bg.clone().unwrap_or_default());
                                                            f_seo_desc_en.set(prod.seo_desc_en.clone().unwrap_or_default());
                                                            f_seo_kw_bg.set(prod.seo_keywords_bg.clone().unwrap_or_default());
                                                            f_seo_kw_en.set(prod.seo_keywords_en.clone().unwrap_or_default());
                                                            f_label_json.set(prod.label_data.clone().unwrap_or_default());
                                                            f_category.set(prod.category_id.clone().unwrap_or_default());
                                                            f_seller.set(prod.seller_id.clone().unwrap_or_default());
                                                            f_active.set(prod.active);
                                                            editing.set(Some(prod.clone()));
                                                            modal_open.set(true);
                                                            let token = crate::auth::sess_token();
                                                            let pid = prod.id.clone();
                                                            spawn(async move {
                                                                if let Ok(vs) = list_variants(token, pid).await {
                                                                    f_variants.set(vs.into_iter().map(|v| VariantRow {
                                                                        id: v.id,
                                                                        name: v.name,
                                                                        sku: v.sku.unwrap_or_default(),
                                                                        price: v.price_cents
                                                                            .map(|c| format!("{:.2}", crate::models::from_cents(c)))
                                                                            .unwrap_or_default(),
                                                                        stock: v.stock_quantity.to_string(),
                                                                    }).collect());
                                                                }
                                                            });
                                                        }
                                                    },
                                                    {i18n::t("common.edit")}
                                                }
                                                button {
                                                    class: "btn btn-danger btn-sm",
                                                    onclick: {
                                                        let id = p.id.clone();
                                                        move |_| { delete_id.set(Some(id.clone())); }
                                                    },
                                                    {i18n::t("common.delete")}
                                                }
                                            }
                                        }
                                    }
                                    } }
                                }
                            }
                        }
                    }
                    Pagination { page: page, total_pages: total_pages }
                }
            }
        }

        Modal {
            is_open: modal_open(),
            title: if editing().is_some() { i18n::t("admin.products.edit_title") } else { i18n::t("admin.products.new_title") },
            on_close: move |_| modal_open.set(false),
            max_width: 700,
            div { class: "form-grid",
                admin_field { label: i18n::t("admin.products.name"), value: f_name }
                admin_field { label: i18n::t("admin.products.code"), value: f_code }
                admin_field { label: i18n::t("admin.products.price_eur"), value: f_price }
                admin_field { label: i18n::t("admin.products.stock"), value: f_stock }
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.products.variants")} }
                    p { class: "hint", {i18n::t("admin.products.variants_hint")} }
                    for (idx, row) in f_variants().iter().enumerate() {
                        div { class: "variant-row", key: "{idx}",
                            input {
                                class: "input", style: "max-width: 160px;",
                                placeholder: i18n::t("admin.products.variant_name"),
                                value: "{row.name}",
                                oninput: move |e| { let mut v = f_variants(); if idx < v.len() { v[idx].name = e.value(); } f_variants.set(v); }
                            }
                            input {
                                class: "input", style: "max-width: 120px;",
                                placeholder: "SKU",
                                value: "{row.sku}",
                                oninput: move |e| { let mut v = f_variants(); if idx < v.len() { v[idx].sku = e.value(); } f_variants.set(v); }
                            }
                            input {
                                class: "input", style: "max-width: 100px;",
                                placeholder: i18n::t("admin.products.variant_price"),
                                value: "{row.price}",
                                oninput: move |e| { let mut v = f_variants(); if idx < v.len() { v[idx].price = e.value(); } f_variants.set(v); }
                            }
                            input {
                                class: "input", style: "max-width: 90px;",
                                placeholder: i18n::t("admin.products.variant_stock"),
                                value: "{row.stock}",
                                oninput: move |e| { let mut v = f_variants(); if idx < v.len() { v[idx].stock = e.value(); } f_variants.set(v); }
                            }
                            button {
                                class: "btn btn-ghost btn-sm",
                                onclick: move |_| { let mut v = f_variants(); if idx < v.len() { v.remove(idx); } f_variants.set(v); },
                                "×"
                            }
                        }
                    }
                    button {
                        class: "btn btn-secondary btn-sm",
                        onclick: move |_| { let mut v = f_variants(); v.push(VariantRow::default()); f_variants.set(v); },
                        {i18n::t("admin.products.add_variant")}
                    }
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.products.category")} }
                select {
                    class: "input",
                    value: "{f_category}",
                    onchange: move |e| f_category.set(e.value()),
                    option { value: "", {i18n::t("catalog.all_categories")} }
                    for c in cats.iter() {
                        option { value: "{c.id}", "{c.name}" }
                    }
                }
            }
            if !seller_list.is_empty() {
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.products.seller")} }
                    select {
                        class: "input",
                        value: "{f_seller}",
                        onchange: move |e| f_seller.set(e.value()),
                        option { value: "", {i18n::t("admin.products.seller_none")} }
                        for (sid, sname) in seller_list.iter() {
                            option { value: "{sid}", "{sname}" }
                        }
                    }
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.products.images")} }
                if !f_images().is_empty() {
                    div { class: "image-chips",
                        for (idx, url) in f_images().iter().cloned().enumerate() {
                            div { key: "{url}", class: "image-chip",
                                img { src: "{url}", alt: "" }
                                button {
                                    r#type: "button",
                                    class: "image-chip-remove",
                                    title: i18n::t("admin.products.remove_image"),
                                    onclick: move |_| {
                                        let mut list = f_images();
                                        if idx < list.len() {
                                            list.remove(idx);
                                            f_images.set(list);
                                        }
                                    },
                                    "×"
                                }
                            }
                        }
                    }
                }
                input {
                    r#type: "file",
                    class: "input",
                    accept: "image/jpeg,image/png,image/webp,image/avif,image/gif",
                    disabled: uploading(),
                    onchange: move |evt: FormEvent| {
                        let Some(file) = evt.files().into_iter().next() else { return };
                        uploading.set(true);
                        error.set(None);
                        spawn(async move {
                            match file.read_bytes().await {
                                Ok(bytes) => {
                                    use base64::Engine;
                                    let encoded =
                                        base64::engine::general_purpose::STANDARD.encode(bytes);
                                    let content_type = file
                                        .content_type()
                                        .unwrap_or_else(|| "application/octet-stream".to_string());
                                    match upload_product_image(
                                        crate::auth::sess_token(),
                                        file.name(),
                                        content_type,
                                        encoded,
                                    )
                                    .await
                                    {
                                        Ok(url) => {
                                            let mut list = f_images();
                                            list.push(url);
                                            f_images.set(list);
                                        }
                                        Err(e) => error.set(Some(tr(&e.to_string()))),
                                    }
                                }
                                Err(_) => error.set(Some(i18n::t("err.image_data").to_string())),
                            }
                            uploading.set(false);
                        });
                    },
                }
                p { class: "muted image-upload-hint",
                    if uploading() {
                        {i18n::t("admin.products.uploading")}
                    } else {
                        {i18n::t("admin.products.images_hint")}
                    }
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.products.description")} }
                textarea {
                    class: "input", rows: 3,
                    value: "{f_desc}",
                    oninput: move |e| f_desc.set(e.value()),
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.products.ai_translate")} }
                div { class: "form-grid",
                    admin_field { label: i18n::t("admin.products.name_bg"), value: f_name }
                    admin_field { label: i18n::t("admin.products.name_en"), value: f_name_en }
                }
                textarea {
                    class: "input", rows: 3, style: "margin-top: 8px;",
                    value: "{f_desc_en}",
                    oninput: move |e| f_desc_en.set(e.value()),
                }
                div { style: "display: flex; gap: 8px; flex-wrap: wrap; margin-top: 8px;",
                    Button {
                        text: i18n::t("admin.products.ai_to_en").to_string(),
                        variant: Some("secondary".to_string()),
                        disabled: Some(ai_busy()),
                        onclick: move |_| {
                            let Some(pid) = editing().as_ref().map(|p| p.id.clone()) else {
                                ai_info.set(i18n::t("admin.products.ai_need_save").to_string());
                                return;
                            };
                            ai_busy.set(true);
                            ai_info.set(String::new());
                            let token = crate::auth::sess_token();
                            spawn(async move {
                                match ai_translate_product(token, pid, "en".to_string()).await {
                                    Ok(t) => {
                                        f_name_en.set(t.name);
                                        f_desc_en.set(t.description);
                                        ai_info.set(i18n::t("admin.products.ai_done").to_string());
                                    }
                                    Err(e) => ai_info.set(tr(&e.to_string())),
                                }
                                ai_busy.set(false);
                            });
                        },
                    }
                    Button {
                        text: i18n::t("admin.products.ai_to_bg").to_string(),
                        variant: Some("secondary".to_string()),
                        disabled: Some(ai_busy()),
                        onclick: move |_| {
                            let Some(pid) = editing().as_ref().map(|p| p.id.clone()) else {
                                ai_info.set(i18n::t("admin.products.ai_need_save").to_string());
                                return;
                            };
                            ai_busy.set(true);
                            ai_info.set(String::new());
                            let token = crate::auth::sess_token();
                            spawn(async move {
                                match ai_translate_product(token, pid, "bg".to_string()).await {
                                    Ok(t) => {
                                        f_name.set(t.name);
                                        f_desc.set(t.description);
                                        ai_info.set(i18n::t("admin.products.ai_done").to_string());
                                    }
                                    Err(e) => ai_info.set(tr(&e.to_string())),
                                }
                                ai_busy.set(false);
                            });
                        },
                    }
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.products.ai_seo")} }
                div { class: "form-grid",
                    admin_field { label: i18n::t("admin.products.seo_title_bg"), value: f_seo_title_bg }
                    admin_field { label: i18n::t("admin.products.seo_title_en"), value: f_seo_title_en }
                    admin_field { label: i18n::t("admin.products.seo_desc_bg"), value: f_seo_desc_bg }
                    admin_field { label: i18n::t("admin.products.seo_desc_en"), value: f_seo_desc_en }
                    admin_field { label: i18n::t("admin.products.seo_keywords_bg"), value: f_seo_kw_bg }
                    admin_field { label: i18n::t("admin.products.seo_keywords_en"), value: f_seo_kw_en }
                }
                div { style: "display: flex; gap: 8px; flex-wrap: wrap; margin-top: 8px;",
                    Button {
                        text: i18n::t("admin.products.ai_seo_bg").to_string(),
                        variant: Some("secondary".to_string()),
                        disabled: Some(ai_busy()),
                        onclick: move |_| {
                            let Some(pid) = editing().as_ref().map(|p| p.id.clone()) else {
                                ai_info.set(i18n::t("admin.products.ai_need_save").to_string());
                                return;
                            };
                            ai_busy.set(true);
                            ai_info.set(String::new());
                            let token = crate::auth::sess_token();
                            spawn(async move {
                                match ai_generate_seo(token, pid, "bg".to_string()).await {
                                    Ok(seo) => {
                                        f_seo_title_bg.set(seo.title);
                                        f_seo_desc_bg.set(seo.description);
                                        f_seo_kw_bg.set(seo.keywords);
                                        ai_info.set(i18n::t("admin.products.ai_done").to_string());
                                    }
                                    Err(e) => ai_info.set(tr(&e.to_string())),
                                }
                                ai_busy.set(false);
                            });
                        },
                    }
                    Button {
                        text: i18n::t("admin.products.ai_seo_en").to_string(),
                        variant: Some("secondary".to_string()),
                        disabled: Some(ai_busy()),
                        onclick: move |_| {
                            let Some(pid) = editing().as_ref().map(|p| p.id.clone()) else {
                                ai_info.set(i18n::t("admin.products.ai_need_save").to_string());
                                return;
                            };
                            ai_busy.set(true);
                            ai_info.set(String::new());
                            let token = crate::auth::sess_token();
                            spawn(async move {
                                match ai_generate_seo(token, pid, "en".to_string()).await {
                                    Ok(seo) => {
                                        f_seo_title_en.set(seo.title);
                                        f_seo_desc_en.set(seo.description);
                                        f_seo_kw_en.set(seo.keywords);
                                        ai_info.set(i18n::t("admin.products.ai_done").to_string());
                                    }
                                    Err(e) => ai_info.set(tr(&e.to_string())),
                                }
                                ai_busy.set(false);
                            });
                        },
                    }
                }
                if !ai_info().is_empty() {
                    p { class: "muted small", "{ai_info()}" }
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.products.ai_extract")} }
                p { class: "hint", {i18n::t("admin.products.ai_extract_hint")} }
                div { style: "display: flex; gap: 8px; flex-wrap: wrap; align-items: center; margin-bottom: 8px;",
                    select {
                        class: "input",
                        style: "max-width: 200px;",
                        value: "{f_label_kind}",
                        onchange: move |e| f_label_kind.set(e.value()),
                        option { value: "food", {i18n::t("admin.products.kind_food")} }
                        option { value: "supplement", {i18n::t("admin.products.kind_supplement")} }
                        option { value: "pet", {i18n::t("admin.products.kind_pet")} }
                        option { value: "machine", {i18n::t("admin.products.kind_machine")} }
                        option { value: "other", {i18n::t("admin.products.kind_other")} }
                    }
                    select {
                        class: "input",
                        style: "max-width: 120px;",
                        value: "{f_label_lang}",
                        onchange: move |e| f_label_lang.set(e.value()),
                        option { value: "bg", "Български" }
                        option { value: "en", "English" }
                    }
                    input {
                        r#type: "file",
                        class: "input",
                        accept: "image/*,application/pdf",
                        disabled: ai_busy(),
                        onchange: move |evt: FormEvent| {
                            let Some(file) = evt.files().into_iter().next() else { return };
                            ai_busy.set(true);
                            ai_info.set(String::new());
                            spawn(async move {
                                match file.read_bytes().await {
                                    Ok(bytes) => {
                                        use base64::Engine;
                                        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
                                        let ctype = file
                                            .content_type()
                                            .unwrap_or_else(|| "application/octet-stream".to_string());
                                        match ai_extract_label(
                                            crate::auth::sess_token(),
                                            f_label_kind(),
                                            f_label_lang(),
                                            file.name(),
                                            ctype,
                                            encoded,
                                        )
                                        .await
                                        {
                                            Ok(json) => {
                                                f_label_json.set(json);
                                                ai_info.set(i18n::t("admin.products.ai_done").to_string());
                                            }
                                            Err(e) => ai_info.set(tr(&e.to_string())),
                                        }
                                    }
                                    Err(_) => ai_info.set(i18n::t("err.ai_document_data").to_string()),
                                }
                                ai_busy.set(false);
                            });
                        },
                    }
                }
                textarea {
                    class: "input", rows: 6,
                    value: "{f_label_json}",
                    oninput: move |e| f_label_json.set(e.value()),
                }
                div { style: "display: flex; gap: 8px; margin-top: 8px;",
                    Button {
                        text: i18n::t("admin.products.ai_to_description").to_string(),
                        variant: Some("secondary".to_string()),
                        onclick: move |_| {
                            let lang = f_label_lang();
                            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&f_label_json()) {
                                let text = crate::models::label_as_text(&value, &lang);
                                if !text.is_empty() {
                                    let mut desc = f_desc();
                                    if !desc.is_empty() {
                                        desc.push_str("\n\n");
                                    }
                                    desc.push_str(&text);
                                    f_desc.set(desc);
                                }
                            }
                        },
                    }
                }
                if !ai_info().is_empty() {
                    p { class: "muted small", "{ai_info()}" }
                }
            }
            label { class: "checkbox", style: "display: flex; align-items: center; gap: 8px; margin-bottom: 14px;",
                input {
                    r#type: "checkbox",
                    checked: f_active(),
                    onchange: move |e| f_active.set(e.checked()),
                }
                {i18n::t("admin.products.active")}
            }
            div { style: "display: flex; gap: 10px; justify-content: flex-end;",
                Button {
                    text: i18n::t("common.save").to_string(),
                    disabled: Some(busy()),
                    onclick: move |_| {
                        let price_cents = crate::models::to_cents(f_price().trim().replace(',', ".").parse::<f64>().unwrap_or(0.0));
                        let stock = f_stock().trim().parse::<i64>().unwrap_or(0);
                        let images = f_images();
                        let cat = f_category();
                        let token = crate::auth::sess_token();
                        let eid = editing().as_ref().map(|p| p.id.clone());
                        busy.set(true);
                        error.set(None);
                        spawn(async move {
                            let settings = ProductSettings {
                                name_en: opt(f_name_en()),
                                description_en: opt(f_desc_en()),
                                seo_title_bg: opt(f_seo_title_bg()),
                                seo_title_en: opt(f_seo_title_en()),
                                seo_desc_bg: opt(f_seo_desc_bg()),
                                seo_desc_en: opt(f_seo_desc_en()),
                                seo_keywords_bg: opt(f_seo_kw_bg()),
                                seo_keywords_en: opt(f_seo_kw_en()),
                                label_data: opt(f_label_json()),
                            };
                            let variants: Vec<crate::models::VariantInput> = f_variants()
                                .iter()
                                .filter(|r| !r.name.trim().is_empty())
                                .map(|r| {
                                    let price_cents = if r.price.trim().is_empty() {
                                        None
                                    } else {
                                        Some(crate::models::to_cents(
                                            r.price.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0),
                                        ))
                                    };
                                    crate::models::VariantInput {
                                        id: if r.id.is_empty() { None } else { Some(r.id.clone()) },
                                        name: r.name.trim().to_string(),
                                        sku: if r.sku.trim().is_empty() { None } else { Some(r.sku.trim().to_string()) },
                                        price_cents,
                                        stock_quantity: r.stock.trim().parse::<i64>().unwrap_or(0),
                                    }
                                })
                                .collect();
                            let seller = f_seller();
                            let result = save_product(
                                token, eid, f_name(), f_code(), f_desc(),
                                price_cents, stock, images,
                                if cat.is_empty() { None } else { Some(cat) },
                                f_active(), settings, variants,
                                if seller.is_empty() { None } else { Some(seller) },
                            ).await;
                            busy.set(false);
                            match result {
                                Ok(_) => { modal_open.set(false); editing.set(None); tick += 1; }
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                        });
                    },
                }
                Button {
                    text: i18n::t("common.cancel").to_string(),
                    variant: Some("secondary".to_string()),
                    onclick: move |_| modal_open.set(false),
                }
            }
        }

        if let Some(id) = delete_id() {
            ConfirmModal {
                is_open: true,
                title: i18n::t("admin.products.delete_title"),
                message: i18n::t("admin.products.delete_text"),
                confirm_label: i18n::t("common.delete"),
                cancel_label: i18n::t("common.cancel"),
                on_confirm: move |_| {
                    let id = id.clone();
                    let token = crate::auth::sess_token();
                    spawn(async move {
                        match delete_product(token, id).await {
                            Ok(()) => { delete_id.set(None); tick += 1; }
                            Err(e) => error.set(Some(tr(&e.to_string()))),
                        }
                    });
                },
                on_cancel: move |_| delete_id.set(None),
            }
        }
    }
}

fn opt(value: String) -> Option<String> {
    let trimmed = value.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

#[component]
fn admin_field(label: String, value: Signal<String>) -> Element {
    rsx! {
        div { class: "form-group",
            label { class: "label", "{label}" }
            input {
                class: "input",
                value: "{value}",
                oninput: move |e| value.set(e.value()),
            }
        }
    }
}
