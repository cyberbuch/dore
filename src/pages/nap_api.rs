use crate::models::vat_split;
use crate::pages::nap_xml::{build_nap_xml, NapArt, NapHeader, NapOrder};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

/// Генерираният файл: XML текст + брой включени поръчки.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NapFile {
    pub xml: String,
    pub order_count: i64,
}

fn date10(s: &str) -> String {
    s.chars().take(10).collect()
}

fn in_month(date: &str, year: i64, month: i64) -> bool {
    date.starts_with(&format!("{:04}-{:02}", year, month))
}

/// ДДС разбивка на ред — същата логика като при фактурите
/// (бруто → нетно + ДДС по ставката на продукта).
fn art_from_line(
    name: &str,
    quantity: i64,
    unit_cents: i64,
    vat_rate: f64,
    discount_share: i64,
) -> NapArt {
    let full = unit_cents * quantity.max(0);
    let gross = (full - discount_share).max(0);
    let (net, vat) = vat_split(gross, vat_rate);
    NapArt {
        name: name.to_string(),
        quantity: quantity as f64,
        unit_net_cents: if quantity > 0 { net / quantity } else { 0 },
        vat_rate,
        vat_cents: vat,
        sum_cents: gross,
    }
}

/// Генерира одиторския XML за даден месец (поръчки с доставка: paid/done).
#[server]
pub async fn generate_nap_file(
    token: String,
    year: i64,
    month: i64,
) -> Result<NapFile, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_admin(&token).await?;
    let _ = user;
    if !(2020..=2100).contains(&year) || !(1..=12).contains(&month) {
        return Err(ServerFnError::new("err.validation"));
    }

    let settings = crate::pages::invoice_api::load_shop_settings()
        .await
        .map_err(ServerFnError::new)?;
    let now = crate::models::now_iso_utc();

    // Поръчки с извършена доставка (платени/изпълнени) — източник за
    // датата на данъчното събитие е paid_at, иначе created_at.
    let rows = query("SELECT * FROM orders WHERE status IN ['paid', 'done']")
        .await
        .map_err(ServerFnError::new)?;

    let mut nap_orders: Vec<NapOrder> = Vec::new();
    for v in rows.iter() {
        let oid = match v.get("id").and_then(|x| x.as_str()) {
            Some(s) => s.to_string(),
            None => continue,
        };
        let paid_at = v
            .get("paid_at")
            .and_then(|x| x.as_str())
            .map(date10)
            .unwrap_or_default();
        let created_at = v
            .get("created_at")
            .and_then(|x| x.as_str())
            .map(date10)
            .unwrap_or_default();
        let event_date = if paid_at.is_empty() { created_at.clone() } else { paid_at.clone() };
        if !in_month(&event_date, year, month) {
            continue;
        }

        let order = match crate::pages::order_api::load_order(&oid).await {
            Ok(Some(o)) => o,
            _ => continue,
        };

        // Отстъпката се разпределя пропорционално по редовете (остатък —
        // в последния), както при фактурите.
        let full_gross: i64 = order
            .lines
            .iter()
            .map(|l| l.unit_price_cents * l.quantity.max(0))
            .sum();
        let discount = order.discount_cents.max(0);

        let mut arts: Vec<NapArt> = Vec::new();
        let mut allocated: i64 = 0;
        for (idx, l) in order.lines.iter().enumerate() {
            let full = l.unit_price_cents * l.quantity.max(0);
            let mut share = if full_gross > 0 {
                ((full as f64) * (discount as f64) / (full_gross as f64)).round() as i64
            } else {
                0
            };
            if idx + 1 == order.lines.len() {
                share = discount - allocated;
            }
            allocated += share;

            let rate = l
                .product
                .as_ref()
                .map(|p| p.vat_rate)
                .filter(|r| *r > 0.0)
                .unwrap_or(20.0);
            let name = l
                .product
                .as_ref()
                .map(|p| p.name.clone())
                .unwrap_or_else(|| l.product_id.clone());
            arts.push(art_from_line(&name, l.quantity, l.unit_price_cents, rate, share));
        }

        // Доставката е ред във файла (както в официалния пример).
        if order.shipping_cents > 0 {
            arts.push(art_from_line(
                "Доставка",
                1,
                order.shipping_cents,
                20.0,
                0,
            ));
        }

        // Документ по чл. 52о — поредният номер на доставката; датата е
        // тази на фактурата (ако има), иначе датата на данъчното събитие.
        let doc_no = crate::pages::invoice_api::ensure_doc_no(&oid)
            .await
            .map_err(ServerFnError::new)?;
        let inv_rows = query(&format!(
            "SELECT date FROM invoice WHERE order_id = type::record({}) LIMIT 1",
            sq(&oid)
        ))
        .await
        .map_err(ServerFnError::new)?;
        let doc_date = match inv_rows.first() {
            Some(iv) => iv
                .get("date")
                .and_then(|x| x.as_str())
                .map(date10)
                .unwrap_or_else(|| event_date.clone()),
            None => event_date.clone(),
        };

        // Начин на плащане: карта през Stripe = 2 (виртуален ПОС).
        let pay_rows = query(&format!(
            "SELECT provider, provider_intent_id FROM payment WHERE order_id = type::record({}) LIMIT 1",
            sq(&oid)
        ))
        .await
        .map_err(ServerFnError::new)?;
        let (paym, trans_n, proc_id) = match pay_rows.first() {
            Some(p) => {
                let provider = p.get("provider").and_then(|x| x.as_str()).unwrap_or("");
                let intent = p
                    .get("provider_intent_id")
                    .and_then(|x| x.as_str())
                    .unwrap_or("");
                if provider == "stripe" {
                    ("2".to_string(), intent.to_string(), "stripe".to_string())
                } else {
                    ("5".to_string(), String::new(), String::new())
                }
            }
            None => ("5".to_string(), String::new(), String::new()),
        };

        let total_net: i64 = arts.iter().map(|a| a.sum_cents - a.vat_cents).sum();
        let total_vat: i64 = arts.iter().map(|a| a.vat_cents).sum();
        let total_gross: i64 = arts.iter().map(|a| a.sum_cents).sum();

        nap_orders.push(NapOrder {
            order_no: order.code.clone(),
            order_date: created_at.clone(),
            doc_no,
            doc_date,
            arts,
            total_net_cents: total_net,
            discount_cents: discount,
            total_vat_cents: total_vat,
            total_gross_cents: total_gross,
            paym,
            pos_n: String::new(),
            trans_n,
            proc_id,
        });
    }

    let header = NapHeader {
        eik: settings.eik.clone(),
        e_shop_n: settings.e_shop_n.clone(),
        domain_name: settings.domain_name.clone(),
        e_shop_type: if settings.e_shop_type == "2" {
            "2".to_string()
        } else {
            "1".to_string()
        },
        creation_date: date10(&now),
        mon: format!("{:02}", month),
        god: format!("{:04}", year),
    };

    let xml = build_nap_xml(&header, &nap_orders, &[], 0);
    Ok(NapFile {
        xml,
        order_count: nap_orders.len() as i64,
    })
}
