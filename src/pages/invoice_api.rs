use crate::models::{vat_split, Invoice, InvoiceLine, ORDER_STATUS_DONE, ORDER_STATUS_PAID};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct ShopSettings {
    pub name: String,
    pub eik: String,
    pub vat_number: String,
    pub address: String,
    pub e_shop_n: String,
    pub domain_name: String,
    /// 1 = собствен домейн, 2 = онлайн платформа
    pub e_shop_type: String,
}

/// Зарежда настройките на магазина (само за сървър).
#[cfg(feature = "server")]
pub async fn load_shop_settings() -> Result<ShopSettings, String> {
    use crate::db::query;

    let rows = query("SELECT key, value FROM setting").await.map_err(|e| e.to_string())?;
    let mut s = ShopSettings::default();
    for v in rows.iter() {
        let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("");
        let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
        match key {
            "shop_name" => s.name = val.to_string(),
            "shop_eik" => s.eik = val.to_string(),
            "shop_vat_number" => s.vat_number = val.to_string(),
            "shop_address" => s.address = val.to_string(),
            "e_shop_n" => s.e_shop_n = val.to_string(),
            "domain_name" => s.domain_name = val.to_string(),
            "e_shop_type" => s.e_shop_type = val.to_string(),
            _ => {}
        }
    }
    Ok(s)
}

#[cfg(feature = "server")]
pub(crate) fn upsert_setting(key: &str, value: &str) -> String {
    format!(
        "UPSERT setting:{} SET key = {}, value = {}",
        key,
        crate::db_helpers::sq(key),
        crate::db_helpers::sq(value.trim())
    )
}

#[server]
pub async fn save_shop_settings(
    token: String,
    settings: ShopSettings,
) -> Result<ShopSettings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;

    let statements = vec![
        upsert_setting("shop_name", &settings.name),
        upsert_setting("shop_eik", &settings.eik),
        upsert_setting("shop_vat_number", &settings.vat_number),
        upsert_setting("shop_address", &settings.address),
        upsert_setting("e_shop_n", &settings.e_shop_n),
        upsert_setting("domain_name", &settings.domain_name),
        upsert_setting("e_shop_type", &settings.e_shop_type),
    ];
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;
    Ok(settings)
}

#[server]
pub async fn get_shop_settings(token: String) -> Result<ShopSettings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    load_shop_settings()
        .await
        .map_err(ServerFnError::new)
}

/// Следващ пореден номер от общата серия документи по чл. 52о
/// (фактури и други документи за доставка — обща номерация).
#[cfg(feature = "server")]
async fn next_doc_number() -> Result<String, String> {
    use crate::db::query;

    let year = crate::models::now_iso_utc()
        .chars()
        .take(4)
        .collect::<String>();
    let key = format!("doc_{}", year);

    // Атомарно увеличение: създава записа при първа употреба.
    let updated = query(&format!(
        "UPSERT counter:{} SET value = IF value = NONE THEN 1 ELSE value + 1 END",
        key
    ))
    .await
    .map_err(|e| e.to_string())?;
    let value = updated
        .first()
        .and_then(|v| v.get("value"))
        .and_then(|x| x.as_i64())
        .unwrap_or(1);
    Ok(format!("{}{:06}", year, value))
}

/// Гарантира документален номер на поръчката (doc_no). Издава се веднъж —
/// при доставка/плащане; фактурата после го ползва като свой номер.
#[cfg(feature = "server")]
pub async fn ensure_doc_no(order_id: &str) -> Result<String, String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let rows = query(&format!(
        "SELECT doc_no FROM ONLY type::record({})",
        sq(order_id)
    ))
    .await
    .map_err(|e| e.to_string())?;
    let existing = rows
        .first()
        .and_then(|v| v.get("doc_no"))
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    if let Some(no) = existing {
        return Ok(no);
    }

    let number = next_doc_number().await?;
    query(&format!(
        "UPDATE orders SET doc_no = {} WHERE id = type::record({}) AND (doc_no = NONE OR doc_no = '')",
        sq(&number),
        sq(order_id)
    ))
    .await
    .map_err(|e| e.to_string())?;
    Ok(number)
}

/// Издава фактура за поръчка, ако няма такава. Връща None за физически
/// лица (те остават само с поръчка) и за вече издадена фактура.
#[cfg(feature = "server")]
pub async fn issue_invoice_for_order(order_id: &str) -> Result<Option<Invoice>, String> {
    use crate::db::{query, transaction_multi};
    use crate::db_helpers::sq;

    let order = crate::pages::order_api::load_order(order_id)
        .await?
        .ok_or("err.order_not_found")?;

    let buyer = match &order.buyer {
        Some(b) if b.is_legal() => b.clone(),
        _ => return Ok(None), // физическо лице — без фактура
    };
    let cc = buyer
        .country
        .as_deref()
        .unwrap_or("BG")
        .trim()
        .to_uppercase();
    if cc == "BG" {
        if buyer.eik.as_deref().unwrap_or("").is_empty() {
            return Err("err.eik_required".to_string());
        }
    } else if buyer.vat_number.as_deref().unwrap_or("").trim().is_empty() {
        return Err("err.vat_required".to_string());
    }

    // Нулево ДДС само за валидна чуждестранна фирма (VIES, OSS плъгин).
    let zero_vat = crate::plugins::oss::is_zero_vat(&order.buyer, order.vies_valid);

    let existing = query(&format!(
        "SELECT id FROM invoice WHERE order_id = type::record({}) LIMIT 1",
        sq(&order.id)
    ))
    .await
    .map_err(|e| e.to_string())?;
    if !existing.is_empty() {
        return Ok(None); // вече издадена
    }

    let settings = load_shop_settings().await?;
    let now = crate::models::now_iso_utc();
    // Дата на данъчното събитие = датата на плащане; обикновено съвпада с
    // датата на издаване, но се записва отделно (задължителен реквизит).
    let vat_date = order
        .paid_at
        .as_deref()
        .map(|s| s[..10.min(s.len())].to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| now[..10.min(now.len())].to_string());

    // Линии: брутна стойност (единична цена × количество) с ДДС разбивка.
    // Отстъпката се разпределя пропорционално по брутните суми (остатъкът
    // отива в последния ред), за да е сумата точна.
    let full_gross: i64 = order
        .lines
        .iter()
        .map(|l| l.unit_price_cents * l.quantity.max(0))
        .sum();
    let discount = order.discount_cents.max(0);

    let mut lines: Vec<InvoiceLine> = Vec::new();
    let mut allocated: i64 = 0;
    for (idx, l) in order.lines.iter().enumerate() {
        let full = l.unit_price_cents * l.quantity.max(0);
        let mut line_gross = if full_gross > 0 {
            full - ((full as f64) * (discount as f64) / (full_gross as f64)).round() as i64
        } else {
            full
        };
        if idx + 1 == order.lines.len() {
            line_gross = full - discount - allocated;
        }
        allocated += line_gross;

        let rate = if zero_vat {
            0.0
        } else {
            l.product
                .as_ref()
                .map(|p| p.vat_rate)
                .filter(|r| *r > 0.0)
                .unwrap_or(20.0)
        };
        let (net, vat) = vat_split(line_gross, rate);
        let name = l
            .product
            .as_ref()
            .map(|p| p.name.clone())
            .unwrap_or_else(|| l.product_id.clone());

        lines.push(InvoiceLine {
            name,
            quantity: l.quantity.max(0),
            unit_net_cents: if l.quantity > 0 { net / l.quantity } else { 0 },
            vat_rate: rate,
            net_cents: net,
            vat_cents: vat,
            gross_cents: line_gross,
        });
    }

    let total_net: i64 = lines.iter().map(|l| l.net_cents).sum();
    let total_vat: i64 = lines.iter().map(|l| l.vat_cents).sum();
    let total_gross: i64 = lines.iter().map(|l| l.gross_cents).sum();

    // Номерът на фактурата е документалният номер на доставката (чл. 52о).
    let number = ensure_doc_no(&order.id).await?;
    let addr = order.address.clone().unwrap_or_default();
    let buyer_address = format!(
        "{}, {} {}, {}",
        addr.street, addr.city, addr.country, addr.phone
    );

    let invoice = Invoice {
        id: format!("invoice:{}", number),
        order_id: order.id.clone(),
        number: number.clone(),
        date: now.clone(),
        vat_date: vat_date.clone(),
        seller_name: settings.name.clone(),
        seller_eik: settings.eik.clone(),
        seller_vat: settings.vat_number.clone(),
        seller_address: settings.address.clone(),
        buyer_type: buyer.buyer_type.clone(),
        buyer_name: addr.name.clone(),
        buyer_company: buyer.company_name.clone().unwrap_or_default(),
        buyer_eik: buyer.eik.clone().unwrap_or_default(),
        buyer_vat: buyer.vat_number.clone().unwrap_or_default(),
        buyer_address,
        buyer_country: cc.clone(),
        note: if zero_vat {
            "Обратно начисляне на ДДС — чл. 156 ЗДДС (OSS)".to_string()
        } else {
            String::new()
        },
        currency_code: order.currency_code.clone(),
        fx_rate: order.fx_rate,
        fx_rate_ecb: {
            // Счетоводно отчитане — по ЕЦБ курс на деня (без надценка).
            let ccy = order.currency_code.clone().unwrap_or_else(|| "EUR".to_string());
            let d = order
                .created_at
                .as_deref()
                .map(|d| d.chars().take(10).collect::<String>());
            match d {
                Some(d) if ccy != "EUR" => Some(crate::server::fx::rate_on(&ccy, &d).await),
                _ => None,
            }
        },
        fx_date: order
            .created_at
            .as_deref()
            .map(|d| d.chars().take(10).collect()),
        lines: lines.clone(),
        total_net_cents: total_net,
        total_vat_cents: total_vat,
        total_gross_cents: total_gross,
    };

    let lines_json = serde_json::to_string(&lines).unwrap_or_else(|_| "[]".to_string());
    let statements = vec![format!(
        "CREATE invoice SET order_id = type::record({}), number = {}, date = {}, \
         vat_date = {}, \
         seller_name = {}, seller_eik = {}, seller_vat = {}, seller_address = {}, \
         buyer_type = {}, buyer_name = {}, buyer_company = {}, buyer_eik = {}, \
         buyer_vat = {}, buyer_address = {}, buyer_country = {}, note = {}, \
         currency_code = {}, fx_rate = {}, fx_rate_ecb = {}, fx_date = {}, \
         lines = {}, total_net_cents = {}, \
         total_vat_cents = {}, total_gross_cents = {}, created_at = time::now()",
        sq(&order.id),
        sq(&number),
        sq(&now),
        sq(&vat_date),
        sq(&invoice.seller_name),
        sq(&invoice.seller_eik),
        sq(&invoice.seller_vat),
        sq(&invoice.seller_address),
        sq(&invoice.buyer_type),
        sq(&invoice.buyer_name),
        sq(&invoice.buyer_company),
        sq(&invoice.buyer_eik),
        sq(&invoice.buyer_vat),
        sq(&invoice.buyer_address),
        sq(&invoice.buyer_country),
        sq(&invoice.note),
        sq(&invoice.currency_code.clone().unwrap_or_else(|| "EUR".to_string())),
        crate::db_helpers::sq_f64(invoice.fx_rate.unwrap_or(1.0)),
        match invoice.fx_rate_ecb {
            Some(r) => crate::db_helpers::sq_f64(r),
            None => "NONE".to_string(),
        },
        match &invoice.fx_date {
            Some(d) => sq(d),
            None => "NONE".to_string(),
        },
        lines_json,
        total_net,
        total_vat,
        total_gross
    )];
    let results = transaction_multi(statements).await.map_err(|e| e.to_string())?;
    // Резултатите са: [BEGIN, CREATE, COMMIT] — вземаме истинския id.
    let mut invoice = invoice;
    if let Some(id) = results
        .get(1)
        .and_then(|rows| rows.first())
        .and_then(|v| v.get("id"))
        .and_then(|x| x.as_str())
    {
        invoice.id = id.to_string();
    }

    Ok(Some(invoice))
}

fn invoice_from_value(v: &Value) -> Option<Invoice> {
    Some(Invoice {
        id: v.get("id")?.as_str()?.to_string(),
        order_id: v.get("order_id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        number: v.get("number").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        date: v.get("date").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        vat_date: v.get("vat_date").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        seller_name: v.get("seller_name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        seller_eik: v.get("seller_eik").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        seller_vat: v.get("seller_vat").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        seller_address: v
            .get("seller_address")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        buyer_type: v.get("buyer_type").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        buyer_name: v.get("buyer_name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        buyer_company: v
            .get("buyer_company")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        buyer_eik: v.get("buyer_eik").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        buyer_vat: v.get("buyer_vat").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        buyer_address: v
            .get("buyer_address")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        buyer_country: v
            .get("buyer_country")
            .and_then(|x| x.as_str())
            .unwrap_or("BG")
            .to_string(),
        note: v.get("note").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        currency_code: v
            .get("currency_code")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        fx_rate: v.get("fx_rate").and_then(|x| x.as_f64()),
        fx_rate_ecb: v.get("fx_rate_ecb").and_then(|x| x.as_f64()),
        fx_date: v
            .get("fx_date")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        lines: v
            .get("lines")
            .and_then(|x| serde_json::from_value(x.clone()).ok())
            .unwrap_or_default(),
        total_net_cents: v.get("total_net_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        total_vat_cents: v.get("total_vat_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        total_gross_cents: v
            .get("total_gross_cents")
            .and_then(|x| x.as_i64())
            .unwrap_or(0),
    })
}

#[server]
pub async fn get_invoice(token: String, order_id: String) -> Result<Option<Invoice>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    let is_admin = user.role == crate::models::ROLE_ADMIN;

    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    if !is_admin && order.user_id != uid {
        return Err(ServerFnError::new("err.forbidden"));
    }

    let rows = query(&format!(
        "SELECT * FROM invoice WHERE order_id = type::record({}) LIMIT 1",
        sq(&order_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(rows.first().and_then(invoice_from_value))
}

#[server]
pub async fn issue_invoice(token: String, order_id: String) -> Result<Invoice, ServerFnError> {
    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    let is_admin = user.role == crate::models::ROLE_ADMIN;

    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    if !is_admin && order.user_id != uid {
        return Err(ServerFnError::new("err.forbidden"));
    }
    if order.status != ORDER_STATUS_PAID && order.status != ORDER_STATUS_DONE {
        return Err(ServerFnError::new("err.invoice_not_yet"));
    }

    match issue_invoice_for_order(&order_id).await.map_err(ServerFnError::new)? {
        Some(inv) => Ok(inv),
        None => get_existing_invoice(&order_id)
            .await
            .map_err(ServerFnError::new)?
            .ok_or_else(|| ServerFnError::new("err.invoice_individual")),
    }
}

#[cfg(feature = "server")]
pub(crate) async fn get_existing_invoice(order_id: &str) -> Result<Option<Invoice>, String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let rows = query(&format!(
        "SELECT * FROM invoice WHERE order_id = type::record({}) LIMIT 1",
        sq(order_id)
    ))
    .await
    .map_err(|e| e.to_string())?;
    Ok(rows.first().and_then(invoice_from_value))
}
