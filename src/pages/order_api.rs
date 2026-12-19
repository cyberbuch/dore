use crate::models::{ORDER_STATUS_DONE, ORDER_STATUS_IN_PROGRESS, ORDER_STATUS_PAID,
    shipping_cents, AddressSnapshot, Coupon, Order, OrderLine,
    OrderLineReq, Product, RESERVATION_TTL_SECS, MAX_ORDER_LINES, ORDER_STATUS_NEW,
    ORDER_STATUS_PENDING_PAYMENT,
};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CouponPreview {
    pub code: String,
    pub discount_type: String,
    pub discount_value: f64,
    pub discount_cents: i64,
}

fn rand_hex(len: usize) -> String {
    crate::models::random_alnum(len).to_lowercase()
}

#[cfg(feature = "server")]
async fn products_by_ids(ids: &[String]) -> Result<HashMap<String, Product>, String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    // id-та са record ids — сравняваме чрез type::record, иначе IN с обикновени
    // низове не намира записите.
    let in_list = ids
        .iter()
        .map(|id| format!("type::record({})", sq(id)))
        .collect::<Vec<_>>()
        .join(", ");
    let rows = query(&format!(
        "SELECT * FROM product WHERE id IN [{}]",
        in_list
    ))
    .await
    .map_err(|e| e.to_string())?;

    let mut map = HashMap::new();
    for v in rows.iter() {
        if let Some(p) = Product::from_value(v, None) {
            map.insert(p.id.clone(), p);
        }
    }
    Ok(map)
}

#[cfg(feature = "server")]
async fn find_coupon(code: &str) -> Result<Option<Coupon>, String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let rows = query(&format!(
        "SELECT * FROM coupon WHERE code = {} LIMIT 1",
        sq(code)
    ))
    .await
    .map_err(|e| e.to_string())?;
    Ok(rows.first().and_then(crate::models::coupon_from_value))
}

/// Проверява купон според текущата поръчка. Връща ключ на грешка или ().
fn check_coupon(coupon: &Coupon, total_cents: i64) -> Result<(), &'static str> {
    if let Some(exp) = &coupon.expires_at {
        // expires_at е ISO UTC низ — лексикографско сравнение е коректно за същия формат.
        if exp.as_str() < crate::models::now_iso_utc().as_str() {
            return Err("err.coupon_expired");
        }
    }
    if coupon.max_usage > 0 && coupon.used_count >= coupon.max_usage {
        return Err("err.coupon_max_usage");
    }
    if total_cents < coupon.min_order_cents {
        return Err("err.coupon_min_order");
    }
    Ok(())
}

/// Редове на поръчката като (product_id, qty, единична цена) — вход за
/// промо сметките (bogo се смята по позиции).
pub type LinePrice = (String, i64, i64);

/// Ефективна отстъпка: standard — върху сумата; bogo — по позиции.
fn effective_discount(coupon: &Coupon, total_cents: i64, lines: &[LinePrice]) -> i64 {
    if coupon.promo_kind == "bogo" {
        crate::models::bogo_discount_cents(coupon, lines).min(total_cents)
    } else {
        crate::models::coupon_discount_cents(coupon, total_cents)
    }
}

/// Най-добрата автоприложима промоция (ако има) за текущата поръчка.
#[cfg(feature = "server")]
async fn best_auto_coupon(
    total_cents: i64,
    lines: &[LinePrice],
) -> Result<Option<Coupon>, String> {
    use crate::db::query;

    let rows = query("SELECT * FROM coupon WHERE auto_apply = true").await.map_err(|e| e.to_string())?;
    let mut best: Option<(Coupon, i64)> = None;
    for row in rows.iter() {
        if let Some(c) = crate::models::coupon_from_value(row) {
            if check_coupon(&c, total_cents).is_err() {
                continue;
            }
            let discount = effective_discount(&c, total_cents, lines);
            if discount > 0 && best.as_ref().map(|(_, d)| discount > *d).unwrap_or(true) {
                best = Some((c, discount));
            }
        }
    }
    Ok(best.map(|(c, _)| c))
}

#[server]
pub async fn validate_coupon(
    code: String,
    lines: Vec<OrderLineReq>,
) -> Result<CouponPreview, ServerFnError> {
    // Публичен ендпойнт — глобален лимит против изброяване на купони.
    if !crate::server::ratelimit::hit(
        "coupon:*",
        120,
        std::time::Duration::from_secs(60),
    ) {
        return Err(ServerFnError::new("err.too_many_attempts"));
    }
    use crate::db::query;
    use crate::db_helpers::sq;

    // Цените идват от базата — както при place_order.
    let mut line_prices: Vec<LinePrice> = Vec::new();
    let mut total_cents = 0i64;
    for l in lines.iter() {
        let mut unit: Option<i64> = None;
        if let Some(vid) = l.variant_id.as_deref().filter(|v| !v.is_empty()) {
            let rows = query(&format!(
                "SELECT price_cents FROM ONLY type::record({})",
                sq(vid)
            ))
            .await
            .map_err(ServerFnError::new)?;
            unit = rows
                .first()
                .and_then(|v| v.get("price_cents"))
                .and_then(|x| x.as_i64());
        }
        if unit.is_none() {
            let rows = query(&format!(
                "SELECT price_cents FROM ONLY type::record({})",
                sq(&l.product_id)
            ))
            .await
            .map_err(ServerFnError::new)?;
            unit = rows
                .first()
                .and_then(|v| v.get("price_cents"))
                .and_then(|x| x.as_i64());
        }
        let unit = unit.unwrap_or(0);
        total_cents += unit * l.quantity;
        line_prices.push((l.product_id.clone(), l.quantity, unit));
    }

    // Празен код = най-добрата автоприложима промоция (2.7).
    let coupon = if code.trim().is_empty() {
        best_auto_coupon(total_cents, &line_prices)
            .await
            .map_err(ServerFnError::new)?
    } else {
        find_coupon(code.trim()).await.map_err(ServerFnError::new)?
    };
    let coupon = coupon.ok_or_else(|| ServerFnError::new("err.coupon_invalid"))?;
    check_coupon(&coupon, total_cents).map_err(ServerFnError::new)?;
    Ok(CouponPreview {
        code: coupon.code.clone(),
        discount_type: coupon.discount_type.clone(),
        discount_value: coupon.discount_value,
        discount_cents: effective_discount(&coupon, total_cents, &line_prices),
    })
}

pub fn order_from_value(v: &Value) -> Option<Order> {
    Some(Order {
        id: v.get("id")?.as_str()?.to_string(),
        code: v.get("code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        user_id: v.get("user_id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        status: v.get("status").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        total_cents: v.get("total_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        discount_cents: v.get("discount_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        shipping_cents: v.get("shipping_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        final_cents: v.get("final_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        coupon_code: v
            .get("coupon_code")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        currency_code: v
            .get("currency_code")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        fx_rate: v.get("fx_rate").and_then(|x| x.as_f64()),
        address: v.get("address").and_then(|x| {
            if x.is_null() {
                None
            } else {
                serde_json::from_value(x.clone()).ok()
            }
        }),
        buyer: v.get("buyer").and_then(|x| {
            if x.is_null() {
                None
            } else {
                serde_json::from_value(x.clone()).ok()
            }
        }),
        lines: Vec::new(),
        created_at: v
            .get("created_at")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        paid_at: v
            .get("paid_at")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        doc_no: v
            .get("doc_no")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        shipping_carrier: v
            .get("shipping_carrier")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        shipping_num: v
            .get("shipping_num")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        shipping_parcel_id: v
            .get("shipping_parcel_id")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        shipping_pdf: v
            .get("shipping_pdf")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        vies_valid: v.get("vies_valid").and_then(|x| x.as_bool()),
        vies_name: v
            .get("vies_name")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        terms_accepted_at: v
            .get("terms_accepted_at")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        guest_token: None,
    })
}

#[cfg(feature = "server")]
async fn load_lines(order_id: &str) -> Result<Vec<OrderLine>, String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let rows = query(&format!(
        "SELECT * FROM order_line WHERE order_id = type::record({})",
        sq(order_id)
    ))
    .await
    .map_err(|e| e.to_string())?;

    let mut lines: Vec<OrderLine> = rows
        .iter()
        .filter_map(|v| {
            Some(OrderLine {
                product_id: v.get("product_id")?.as_str()?.to_string(),
                quantity: v.get("quantity").and_then(|x| x.as_i64()).unwrap_or(0),
                unit_price_cents: v.get("unit_price_cents").and_then(|x| x.as_i64()).unwrap_or(0),
                variant_id: v.get("variant_id").and_then(|x| x.as_str()).map(|s| s.to_string()),
                seller_id: v.get("seller_id").and_then(|x| x.as_str()).map(|s| s.to_string()),
                product: None,
            })
        })
        .collect();

    let ids: Vec<String> = lines.iter().map(|l| l.product_id.clone()).collect();
    let products = products_by_ids(&ids).await?;
    for line in lines.iter_mut() {
        line.product = products.get(&line.product_id).cloned();
    }
    Ok(lines)
}

#[cfg(feature = "server")]
pub async fn load_order(order_id: &str) -> Result<Option<Order>, String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let full_id = if order_id.contains(':') {
        order_id.to_string()
    } else {
        format!("orders:{}", order_id)
    };
    let rows = query(&format!(
        "SELECT * FROM ONLY type::record({})",
        sq(&full_id)
    ))
    .await
    .map_err(|e| e.to_string())?;
    let value = match rows.first() {
        Some(v) => v.clone(),
        None => return Ok(None),
    };
    let mut order = match order_from_value(&value) {
        Some(o) => o,
        None => return Ok(None),
    };
    order.lines = load_lines(&order.id).await?;
    Ok(Some(order))
}

#[server]
pub async fn get_order(token: String, id: String) -> Result<Option<Order>, ServerFnError> {
    let user = crate::server::guard::require_user(&token).await?;
    let order = load_order(&id).await.map_err(ServerFnError::new)?;
    match order {
        Some(o) if o.user_id == user.id.clone().unwrap_or_default() => Ok(Some(o)),
        Some(_) => Err(ServerFnError::new("err.forbidden")),
        None => Ok(None),
    }
}

/// Намира потребител по имейл или създава „guest“ запис (без парола) —
/// за guest checkout. При регистрация с имейла записът става пълен акаунт.
#[cfg(feature = "server")]
async fn find_or_create_guest(email: &str, name: &str) -> Result<crate::models::User, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::{sq, sq_opt};
    let rows = query(&format!(
        "SELECT * FROM user WHERE email = {} LIMIT 1",
        sq(email)
    ))
    .await
    .map_err(ServerFnError::new)?;
    if let Some(u) = rows
        .first()
        .cloned()
        .and_then(|v| serde_json::from_value(v).ok())
    {
        return Ok(u);
    }
    let rows = query(&format!(
        "CREATE user SET email = {}, name = {}, role = {}, is_active = true",
        sq(email),
        sq_opt(&Some(name.to_string())),
        sq(crate::models::ROLE_GUEST)
    ))
    .await
    .map_err(ServerFnError::new)?;
    rows.first()
        .cloned()
        .and_then(|v| serde_json::from_value(v).ok())
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

#[server]
pub async fn place_order(
    token: String,
    lines: Vec<OrderLineReq>,
    coupon_code: Option<String>,
    address: Option<AddressSnapshot>,
    buyer: Option<crate::models::BuyerInfo>,
    accept_terms: bool,
) -> Result<Order, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::{sq, sq_opt};

    if !accept_terms {
        return Err(ServerFnError::new("err.terms_required"));
    }

    // Guest checkout: без токен — потребител по имейл от адреса (guest запис).
    // Сесия се издава САМО за guest запис (без парола) — иначе ще е takeover
    // на чужд акаунт само по познат имейл.
    let user = if token.trim().is_empty() {
        let email = address
            .as_ref()
            .and_then(|a| a.email.clone())
            .unwrap_or_default();
        let email = email.trim().to_lowercase();
        if !crate::pages::login::valid_email(&email) {
            return Err(ServerFnError::new("err.invalid_email"));
        }
        let name = address.as_ref().map(|a| a.name.clone()).unwrap_or_default();
        find_or_create_guest(&email, &name).await?
    } else {
        crate::server::guard::require_user(&token).await?
    };

    // Данни за фактура: юридическо лице изисква фирма. България — ЕИК и
    // по желание данъчен номер; чужбина — данъчен номер, който се
    // проверява в VIES (при активен OSS плъгин) и дава нулево ДДС.
    let mut vies_valid: Option<bool> = None;
    let mut vies_name: Option<String> = None;

    if let Some(b) = &buyer {
        if b.is_legal() {
            let company_ok = b
                .company_name
                .as_deref()
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false);
            if !company_ok {
                return Err(ServerFnError::new("err.company_required"));
            }
            let cc = b
                .country
                .as_deref()
                .unwrap_or("BG")
                .trim()
                .to_uppercase();
            let oss_on = crate::pages::admin_api::plugin_enabled("oss")
                .await
                .unwrap_or(false);
            if cc == "BG" {
                crate::validate::validate_eik(b.eik.as_deref().unwrap_or(""))
                    .map_err(ServerFnError::new)?;
                crate::validate::validate_vat_number(b.vat_number.as_deref().unwrap_or(""))
                    .map_err(ServerFnError::new)?;
                if oss_on {
                    // VIES по данъчен номер (или ЕИК) — допълнителни данни,
                    // не е задължително за българска продажба.
                    if let Some(num) = vat_candidate_bg(b) {
                        if let Ok(r) = crate::plugins::oss::check_vies("BG", &num).await {
                            vies_valid = Some(r.valid);
                            vies_name = Some(r.name);
                        }
                    }
                }
            } else {
                if !oss_on {
                    return Err(ServerFnError::new("err.oss_not_enabled"));
                }
                let vat = b.vat_number.as_deref().unwrap_or("").trim();
                if vat.is_empty() {
                    return Err(ServerFnError::new("err.vat_required"));
                }
                crate::validate::validate_vat_number(vat).map_err(ServerFnError::new)?;
                let num = strip_country_prefix(vat, &cc);
                let r = crate::plugins::oss::check_vies(&cc, &num)
                    .await
                    .map_err(ServerFnError::new)?;
                if !r.valid {
                    return Err(ServerFnError::new("err.vies_invalid"));
                }
                vies_valid = Some(true);
                vies_name = Some(r.name);
            }
        }
    }

    // За чуждестранна фирма ЕИК-ът не е валиден реквизит — изчистване,
    // за да не се записва данъчният номер на чуждата държава в това поле.
    let buyer = buyer.map(|mut b| {
        if b.is_legal() {
            let cc = b.country.as_deref().unwrap_or("BG").trim().to_uppercase();
            if cc != "BG" {
                b.eik = None;
            }
        }
        b
    });

    if lines.is_empty() {
        return Err(ServerFnError::new("err.cart_empty"));
    }
    if lines.len() > MAX_ORDER_LINES {
        return Err(ServerFnError::new("err.order_lines_limit"));
    }

    let mut merged: Vec<OrderLineReq> = Vec::new();
    for l in lines {
        if l.quantity < 1 {
            return Err(ServerFnError::new("err.invalid_quantity"));
        }
        if let Some(existing) = merged.iter_mut().find(|e| e.product_id == l.product_id && e.variant_id == l.variant_id) {
            existing.quantity += l.quantity;
        } else {
            merged.push(l);
        }
    }

    let ids: Vec<String> = merged.iter().map(|l| l.product_id.clone()).collect();
    let products = products_by_ids(&ids)
        .await
        .map_err(ServerFnError::new)?;
    for l in merged.iter() {
        if !products.contains_key(&l.product_id) {
            return Err(ServerFnError::new("err.product_not_found"));
        }
    }

    // Варианти: зареждаме ги и цената става variant.price_cents или на продукта.
    let vids: Vec<String> = merged
        .iter()
        .filter_map(|l| l.variant_id.clone())
        .collect();
    let mut variants_map: HashMap<String, (String, Option<i64>, i64, i64)> = HashMap::new();
    if !vids.is_empty() {
        let vrows = query(&format!(
            "SELECT * FROM variant WHERE id IN [{}]",
            vids.iter().map(|id| format!("type::record({})", sq(id))).collect::<Vec<_>>().join(", ")
        ))
        .await
        .map_err(ServerFnError::new)?;
        for v in vrows.iter() {
            let id = v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let pid = v.get("product_id").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let price = v.get("price_cents").and_then(|x| x.as_i64());
            let stock = v.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0);
            let reserved = v.get("reserved_quantity").and_then(|x| x.as_i64()).unwrap_or(0);
            variants_map.insert(crate::models::record_key(&id).to_string(), (pid, price, stock, reserved));
        }
    }
    for l in merged.iter() {
        if let Some(vid) = &l.variant_id {
            let key = crate::models::record_key(vid).to_string();
            match variants_map.get(&key) {
                Some((pid, _, _, _)) if crate::models::record_key(pid) == crate::models::record_key(&l.product_id) => {}
                _ => return Err(ServerFnError::new("err.product_not_found")),
            }
        }
    }
    let line_price = |l: &OrderLineReq| -> i64 {
        if let Some(vid) = &l.variant_id {
            let key = crate::models::record_key(vid).to_string();
            if let Some((_, price, _, _)) = variants_map.get(&key) {
                return price.unwrap_or_else(|| products.get(&l.product_id).unwrap().price_cents);
            }
        }
        products.get(&l.product_id).unwrap().price_cents
    };
    let total_cents: i64 = merged.iter().map(|l| line_price(l) * l.quantity).sum();

    // Купонът се валидира преди транзакцията (за читав ключ на грешка),
    // а броячът се инкрементира в транзакцията. Без код — автоприложима
    // промоция, ако има подходяща (ROADMAP 2.7).
    let line_prices: Vec<LinePrice> = merged
        .iter()
        .map(|l| (l.product_id.clone(), l.quantity, line_price(l)))
        .collect();
    let coupon = match coupon_code.as_deref().filter(|c| !c.trim().is_empty()) {
        Some(code) => {
            let c = find_coupon(code.trim())
                .await
                .map_err(ServerFnError::new)?
                .ok_or_else(|| ServerFnError::new("err.coupon_invalid"))?;
            check_coupon(&c, total_cents).map_err(ServerFnError::new)?;
            Some(c)
        }
        None => best_auto_coupon(total_cents, &line_prices)
            .await
            .map_err(ServerFnError::new)?,
    };
    let discount_cents = coupon
        .as_ref()
        .map(|c| effective_discount(c, total_cents, &line_prices))
        .unwrap_or(0);
    let shipping = shipping_cents(total_cents);
    let final_cents = (total_cents - discount_cents).max(0) + shipping;

    let uid = user.id.clone().unwrap_or_default();
    let order_key = format!("o{}", rand_hex(12));
    let order_ident = format!("orders:{}", order_key);
    let code = crate::models::generate_order_code();

    // Разпределение по склад (MSI, ROADMAP 2.6): всеки ред се поема от един
    // склад; атомарната защита остава FOR + THROW в транзакцията.
    let mut allocs: HashMap<String, crate::server::stock::Allocation> = HashMap::new();
    for l in merged.iter() {
        let key = format!("{}|{}", l.product_id, l.variant_id.clone().unwrap_or_default());
        let a = crate::server::stock::allocate_warehouse(
            &l.product_id,
            l.variant_id.as_deref(),
            l.quantity,
        )
        .await
        .map_err(ServerFnError::new)?;
        allocs.insert(key, a);
    }

    let line_defs: Vec<Value> = merged
        .iter()
        .map(|l| {
            let a = &allocs[&format!("{}|{}", l.product_id, l.variant_id.clone().unwrap_or_default())];
            // Продавач (marketplace): копира се от продукта към реда на поръчката.
            let seller = products
                .get(&l.product_id)
                .and_then(|p| p.seller_id.clone())
                .unwrap_or_default();
            serde_json::json!({
                "id": l.product_id,
                "vid": l.variant_id.clone().unwrap_or_default(),
                "qty": l.quantity,
                "price": line_price(l),
                "wh": a.warehouse_id,
                "level": a.level_id,
                "seller": seller,
            })
        })
        .collect();
    let lines_json = serde_json::to_string(&line_defs).unwrap_or_else(|_| "[]".to_string());

    let address_sql = match &address {
        Some(a) => serde_json::to_string(a).unwrap_or_else(|_| "NONE".to_string()),
        None => "NONE".to_string(),
    };

    let buyer_sql = match &buyer {
        Some(b) => serde_json::to_string(b).unwrap_or_else(|_| "NONE".to_string()),
        None => "NONE".to_string(),
    };
    let vies_valid_sql = match vies_valid {
        Some(true) => "true".to_string(),
        Some(false) => "false".to_string(),
        None => "NONE".to_string(),
    };
    let vies_name_sql = sq_opt(&vies_name);

    // Валута на продажбата и дневен курс (с надценка за риск) — записът е в EUR.
    let order_ccy = crate::server::fx::shop_currency()
        .await
        .unwrap_or_else(|_| "EUR".to_string());
    let order_rate = crate::server::fx::sale_rate(&order_ccy)
        .await
        .unwrap_or(1.0);

    let mut script = format!(
        "LET $uid = {};\n\
         LET $lines = {};\n\
         LET $order = type::record('{}');\n\
         CREATE {} SET code = {}, user_id = type::record($uid), status = '{}', \
         total_cents = {}, discount_cents = {}, shipping_cents = {}, final_cents = {}, \
         coupon_code = {}, currency_code = {}, fx_rate = {}, address = {}, buyer = {}, \
         vies_valid = {}, vies_name = {}, \
         created_at = time::now(), terms_accepted_at = time::now();\n\
         FOR $line IN $lines {{\n\
             LET $pid = $line.id;\n\
             LET $vid = $line.vid;\n\
             LET $qty = $line.qty;\n\
             LET $sid = IF $line.seller != '' {{ type::record($line.seller) }} ELSE {{ NONE }};\n\
             LET $payout = IF $line.seller != '' {{ 'pending' }} ELSE {{ NONE }};\n\
             IF $vid != '' {{\n\
                 LET $qty_before = type::record($vid).reserved_quantity;\n\
                 UPDATE variant SET reserved_quantity = reserved_quantity + $qty \
                     WHERE id = type::record($vid) AND stock_quantity - reserved_quantity >= $qty;\n\
                 LET $qty_after = type::record($vid).reserved_quantity;\n\
                 IF $qty_after - $qty_before != $qty {{ THROW 'err.insufficient_stock'; }};\n\
                 CREATE order_line SET order_id = $order, product_id = type::record($pid), \
                     variant_id = type::record($vid), quantity = $qty, unit_price_cents = $line.price, \
                     seller_id = $sid, payout_status = $payout;\n\
                 CREATE stock_reservation SET order_id = $order, product_id = type::record($pid), \
                     variant_id = type::record($vid), quantity = $qty, status = 'active', \
                     warehouse = type::record($line.wh), level = type::record($line.level), \
                     expires_at = time::now() + {}s;\n\
             }} ELSE {{\n\
                 LET $qty_before = type::record($pid).reserved_quantity;\n\
                 UPDATE product SET reserved_quantity = reserved_quantity + $qty \
                     WHERE id = type::record($pid) AND stock_quantity - reserved_quantity >= $qty;\n\
                 LET $qty_after = type::record($pid).reserved_quantity;\n\
                 IF $qty_after - $qty_before != $qty {{ THROW 'err.insufficient_stock'; }};\n\
                 CREATE order_line SET order_id = $order, product_id = type::record($pid), \
                     variant_id = NONE, quantity = $qty, unit_price_cents = $line.price, \
                     seller_id = $sid, payout_status = $payout;\n\
                 CREATE stock_reservation SET order_id = $order, product_id = type::record($pid), \
                     variant_id = NONE, quantity = $qty, status = 'active', \
                     warehouse = type::record($line.wh), level = type::record($line.level), \
                     expires_at = time::now() + {}s;\n\
             }};\n\
         }};\n",
        sq(&uid),
        lines_json,
        order_ident,
        order_ident,
        sq(&code),
        ORDER_STATUS_PENDING_PAYMENT,
        total_cents,
        discount_cents,
        shipping,
        final_cents,
        // Записваме кода на ефективния купон — и при автопромоция.
        sq_opt(&coupon
            .as_ref()
            .map(|c| c.code.clone())
            .or_else(|| coupon_code.clone())),
        sq_opt(&Some(order_ccy)),
        crate::db_helpers::sq_f64(order_rate),
        address_sql,
        buyer_sql,
        vies_valid_sql,
        vies_name_sql,
        RESERVATION_TTL_SECS,
        RESERVATION_TTL_SECS,
    );

    if let Some(c) = &coupon {
        // Guard-нат инкремент в транзакцията: при едновременни поръчки
        // max_usage не може да се надхвърли (проверката извън транзакцията
        // е само за по-четава грешка).
        script.push_str(&format!(
            "LET $upd = (UPDATE coupon SET used_count = used_count + 1 \
             WHERE id = type::record({}) AND (max_usage <= 0 OR used_count < max_usage));\n\
             IF array::len($upd) = 0 {{ THROW 'err.coupon_max_usage'; }}\n",
            sq(&c.id)
        ));
    }

    // Цялата поръчка е една транзакция: при провал на резервация/купон нищо
    // не се записва (без сиромашки поръчки).
    crate::db::transaction(vec![script])
        .await
        .map_err(ServerFnError::new)?;

    let mut order = load_order(&order_ident)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.generic"))?;

    // Guest checkout: издаваме сесия САМО ако потребителят е guest запис
    // (без парола). За съществуващ регистриран акаунт — не, иначе всеки
    // знаещ чужд имейл получава достъп.
    if token.trim().is_empty() && user.role == crate::models::ROLE_GUEST {
        if let Ok(t) = crate::server::session::issue(&uid).await {
            order.guest_token = Some(t);
        }
    }

    crate::server::notifier::push_order_event(
        &order.user_id,
        crate::models::EVENT_ORDER_CREATED,
        serde_json::json!({
            "code": order.code.clone(),
            "total": format!("{:.2} €", crate::models::from_cents(order.final_cents)),
        }),
    )
    .await;

    crate::server::webhooks::emit("order.created", &order_ident).await;

    Ok(order)
}

/// Почиства изтекли резервации: връща наличността, отменя чакащите плащане
/// поръчки и маркира резервациите като released. Извиква се от фоновия tick.
#[cfg(feature = "server")]
pub async fn sweep_expired_reservations(batch: i64) -> Result<usize, crate::error::AppError> {
    use crate::db::{query, transaction_multi};
    use crate::db_helpers::sq;
    
    use std::collections::BTreeMap;

    let rows = query(&format!(
        "SELECT * FROM stock_reservation WHERE status = 'active' AND expires_at < time::now() LIMIT {}",
        batch
    ))
    .await?;

    let mut by_order: BTreeMap<String, Vec<(String, Option<String>, i64)>> = BTreeMap::new();
    for v in rows.iter() {
        let oid = v
            .get("order_id")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let pid = v
            .get("product_id")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let vid = v
            .get("variant_id")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string());
        let qty = v.get("quantity").and_then(|x| x.as_i64()).unwrap_or(0);
        if oid.is_empty() || pid.is_empty() {
            continue;
        }
        by_order.entry(oid).or_default().push((pid, vid, qty));
    }

    let mut released = 0usize;
    for (oid, items) in by_order {
        let order_rows = query(&format!(
            "SELECT status FROM ONLY type::record({})",
            sq(&oid)
        ))
        .await?;
        let status = order_rows
            .first()
            .and_then(|v| v.get("status"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();

        // Платена/в обработка поръчка: стокът вече е комитнат — маркираме
        // резервацията като committed, без да връщаме reserved_quantity.
        let paid_like = matches!(
            status.as_str(),
            s if s == ORDER_STATUS_PAID || s == ORDER_STATUS_IN_PROGRESS || s == ORDER_STATUS_DONE
        );

        let mut statements: Vec<String> = Vec::new();
        if paid_like {
            statements.push(format!(
                "UPDATE stock_reservation SET status = 'committed' WHERE order_id = type::record({}) \
                 AND status = 'active'",
                sq(&oid)
            ));
        } else {
            // pending/new/cancelled/payment_failed — освобождаваме резервирания сток.
            for (pid, vid, qty) in items.iter() {
                match vid {
                    Some(vid) => statements.push(format!(
                        "UPDATE variant SET reserved_quantity = reserved_quantity - {} \
                         WHERE id = type::record({}) AND reserved_quantity >= {}",
                        qty,
                        sq(vid),
                        qty
                    )),
                    None => statements.push(format!(
                        "UPDATE product SET reserved_quantity = reserved_quantity - {} \
                         WHERE id = type::record({}) AND reserved_quantity >= {}",
                        qty,
                        sq(pid),
                        qty
                    )),
                }
            }
            statements.push(format!(
                "UPDATE stock_reservation SET status = 'released' WHERE order_id = type::record({}) \
                 AND status = 'active'",
                sq(&oid)
            ));
            // Само все още неплатени поръчки се отменят.
            if status == ORDER_STATUS_PENDING_PAYMENT || status == ORDER_STATUS_NEW {
                statements.push(format!(
                    "UPDATE orders SET status = 'cancelled' WHERE id = type::record({})",
                    sq(&oid)
                ));
            }
        }

        transaction_multi(statements).await?;
        released += 1;
    }

    Ok(released)
}

pub(crate) fn vat_candidate_bg(b: &crate::models::BuyerInfo) -> Option<String> {
    let vat = b.vat_number.as_deref().unwrap_or("").trim().to_uppercase();
    let digits: String = vat.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 9 {
        return Some(digits);
    }
    let eik = b.eik.as_deref().unwrap_or("").trim();
    if eik.len() == 9 && eik.chars().all(|c| c.is_ascii_digit()) {
        return Some(eik.to_string());
    }
    None
}

pub(crate) fn strip_country_prefix(vat: &str, cc: &str) -> String {
    let cleaned: String = vat
        .trim()
        .to_uppercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if cleaned.starts_with(cc) {
        cleaned[cc.len()..].to_string()
    } else {
        cleaned
    }
}

/// Проверка на данъчен номер в VIES (EO потребител — checkout, и админ).
#[server]
pub async fn vies_check(
    token: String,
    country: String,
    number: String,
) -> Result<crate::pages::admin_api::ViesResult, ServerFnError> {
    crate::server::guard::require_user(&token).await?;
    crate::plugins::oss::check_vies(&country, &number)
        .await
        .map_err(ServerFnError::new)
}

/// Дали OSS плъгинът е активен (публичен флаг за checkout).
#[server]
pub async fn oss_enabled() -> Result<bool, ServerFnError> {
    crate::pages::admin_api::plugin_enabled("oss")
        .await
        .map_err(ServerFnError::new)
}
