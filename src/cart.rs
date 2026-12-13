//! Клиентска количка — localStorage като източник на истина (както в
//! оригиналния GoShop). Сървърът при поръчка преизчислява цени и наличности.

use crate::models::{to_cents, CartItem};
use dioxus::prelude::*;

const STORAGE_KEY: &str = "doshop_cart_v1";

pub static CART_ITEMS: GlobalSignal<Vec<CartItem>> = Signal::global(Vec::new);

/// Зарежда количката от браузъра. Само на клиента, само във фаза след
/// монтиране (не при SSR — иначе хидратацията се рхошавя).
pub fn init_from_storage() {
    #[cfg(feature = "web")]
    {
        let stored = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten());
        if let Some(raw) = stored {
            if let Ok(serde_json::Value::Array(arr)) = serde_json::from_str::<serde_json::Value>(&raw) {
                let items: Vec<CartItem> = arr
                    .into_iter()
                    .filter_map(|v| serde_json::from_value(v).ok())
                    .collect();
                *CART_ITEMS.write() = items;
            }
        }
    }
}

fn persist(items: &[CartItem]) {
    #[cfg(not(feature = "web"))]
    let _ = items;
    #[cfg(feature = "web")]
    {
        if let Ok(raw) = serde_json::to_string(items) {
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
                let _ = storage.set_item(STORAGE_KEY, &raw);
            }
        }
    }
}

fn update(items: Vec<CartItem>) {
    let server = is_server_cart();
    *CART_ITEMS.write() = items.clone();
    persist(&items);
    // Регистриран потребител (не guest) — синхронизираме със сървъра.
    if server {
        let reqs: Vec<crate::models::OrderLineReq> = items
            .iter()
            .map(|i| crate::models::OrderLineReq {
                product_id: i.product_id.clone(),
                quantity: i.quantity,
                variant_id: i.variant_id.clone(),
            })
            .collect();
        let token = crate::auth::sess_token();
        spawn(async move {
            let _ = crate::pages::cart_api::cart_sync(token, reqs).await;
        });
    }
}

/// True ако текущият потребител е регистриран (server-side количка).
pub fn is_server_cart() -> bool {
    crate::auth::CURRENT_USER
        .peek()
        .as_ref()
        .map(|u| u.role != crate::models::ROLE_GUEST)
        .unwrap_or(false)
}

/// Зарежда количката от сървъра (при старт с валидна сесия на регистриран).
pub async fn load_server_cart() {
    let token = crate::auth::sess_token();
    if let Ok(items) = crate::pages::cart_api::cart_get(token).await {
        *CART_ITEMS.write() = items.clone();
        persist(&items);
    }
}

/// При логин — мерж на localStorage количката в server-side и зареждане.
pub async fn merge_local_cart() {
    let local: Vec<crate::models::OrderLineReq> = CART_ITEMS
        .peek()
        .iter()
        .map(|i| crate::models::OrderLineReq {
            product_id: i.product_id.clone(),
            quantity: i.quantity,
            variant_id: i.variant_id.clone(),
        })
        .collect();
    let token = crate::auth::sess_token();
    if let Ok(items) = crate::pages::cart_api::cart_merge_local(token, local).await {
        *CART_ITEMS.write() = items.clone();
        persist(&items);
    }
}

/// „Запазено за по-късно“: мести артикула от количката в запазени.
pub async fn save_for_later(product_id: String, variant_id: Option<String>) {
    let mut items = CART_ITEMS.peek().clone();
    items.retain(|i| !(i.product_id == product_id && i.variant_id == variant_id));
    update(items);
    if is_server_cart() {
        let token = crate::auth::sess_token();
        let _ = crate::pages::cart_api::cart_save_item(token, Some(product_id), variant_id, true).await;
    }
}

/// Връща запазен артикул в количката.
pub async fn move_to_cart(product_id: String, variant_id: Option<String>) {
    if is_server_cart() {
        let token = crate::auth::sess_token();
        if let Ok(items) = crate::pages::cart_api::cart_save_item(token, Some(product_id), variant_id, false).await {
            *CART_ITEMS.write() = items.clone();
            persist(&items);
        }
    }
}

/// Премахва артикул от „запазено за по-късно“.
pub async fn remove_saved(product_id: String, variant_id: Option<String>) {
    if is_server_cart() {
        let token = crate::auth::sess_token();
        let _ = crate::pages::cart_api::cart_saved_remove(token, product_id, variant_id).await;
    }
}

pub fn cart_items() -> Vec<CartItem> {
    CART_ITEMS.read().clone()
}

pub fn item_count() -> i64 {
    CART_ITEMS.read().iter().map(|i| i.quantity).sum()
}

pub fn subtotal_cents() -> i64 {
    CART_ITEMS
        .read()
        .iter()
        .map(|i| to_cents(i.price) * i.quantity.max(0))
        .sum()
}

#[allow(clippy::too_many_arguments)]
pub fn add_to_cart(
    product_id: String,
    product_code: String,
    name: String,
    price: f64,
    images: Vec<String>,
    stock_quantity: i64,
    quantity: i64,
    variant_id: Option<String>,
    variant_name: Option<String>,
) {
    let mut items = cart_items();
    // Един и същ продукт с різни варианти = отделни редове.
    if let Some(existing) = items
        .iter_mut()
        .find(|i| i.product_id == product_id && i.variant_id == variant_id)
    {
        existing.quantity += quantity;
        existing.name = name;
        existing.price = price;
        existing.images = images;
        existing.stock_quantity = stock_quantity;
        existing.variant_name = variant_name;
    } else {
        items.push(CartItem {
            product_id,
            product_code,
            quantity,
            name,
            price,
            images,
            stock_quantity,
            variant_id,
            variant_name,
        });
    }
    update(items);
}

pub fn set_quantity(product_id: &str, variant_id: Option<&str>, quantity: i64) {
    let mut items = cart_items();
    let matches = |i: &CartItem| i.product_id == product_id && i.variant_id.as_deref() == variant_id;
    if quantity <= 0 {
        items.retain(|i| !matches(i));
    } else if let Some(item) = items.iter_mut().find(|i| matches(i)) {
        item.quantity = quantity;
    }
    update(items);
}

pub fn remove(product_id: &str, variant_id: Option<&str>) {
    let mut items = cart_items();
    items.retain(|i| !(i.product_id == product_id && i.variant_id.as_deref() == variant_id));
    update(items);
}

pub fn clear_cart() {
    update(Vec::new());
}
