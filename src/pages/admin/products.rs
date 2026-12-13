use crate::components::common::{Alert, Button, ConfirmModal, Modal};
use crate::components::catalog::Pagination;
use crate::i18n::{self, tr};
use crate::models::{Category, Product, ROLE_ADMIN};
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::{
    add_product_stock, admin_list_products, delete_product, save_product, upload_product_image,
};
use crate::pages::catalog_api::list_categories;
use dioxus::prelude::*;

#[component]
pub fn AdminProducts() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if user.as_ref().map(|u| u.role.as_str()) != Some(ROLE_ADMIN) {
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
    let mut f_active = use_signal(|| true);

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
                    f_category.set(String::new()); f_active.set(true);
                    editing.set(None); modal_open.set(true);
                },
                {i18n::t("admin.new")}
            }
        }

        match &*products.read() {
            None => rsx! { crate::components::common::LoadingSpinner {} },
            Some(Err(e)) => rsx! {
                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
            },
            Some(Ok(list)) => {
                let total_pages = list.pagination.total_pages;
                let rows = list.items.clone();
                rsx! {
                    div { class: "card table-wrap",
                        table { class: "table",
                            thead {
                                tr {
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
                                    tr {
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
                                                            f_category.set(prod.category_id.clone().unwrap_or_default());
                                                            f_active.set(prod.active);
                                                            editing.set(Some(prod.clone()));
                                                            modal_open.set(true);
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
                            let result = save_product(
                                token, eid, f_name(), f_code(), f_desc(),
                                price_cents, stock, images,
                                if cat.is_empty() { None } else { Some(cat) },
                                f_active(),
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
