#![cfg(feature = "server")]

//! Мулти-валута (ROADMAP 2.8): курсове според ЕЦБ eurofxref.
//! Източник: https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml
//! (дневен) и eurofxref-hist-90d.xml (история 90 дни). EUR е базова (1.0).

use crate::db::query;
use crate::db_helpers::sq;

/// Дата от базата (UTC) като YYYY-MM-DD — без допълнителни зависимости.
async fn now_date() -> Result<String, String> {
    let rows = query("RETURN type::string(time::now())")
        .await
        .map_err(|e| e.to_string())?;
    Ok(rows
        .first()
        .and_then(|v| v.as_str())
        .map(|s| s.chars().take(10).collect())
        .unwrap_or_default())
}

/// Валутата на продажбата от настройките (по подразбиране EUR).
pub async fn shop_currency() -> Result<String, String> {
    let rows = query("SELECT `value` FROM setting WHERE `key` = 'shop_currency'")
        .await
        .map_err(|e| e.to_string())?;
    Ok(rows
        .first()
        .and_then(|v| v.get("value"))
        .and_then(|x| x.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("EUR")
        .to_string())
}

/// Надценка в % за валутен риск (комерсиален курс срещу ЕЦБ). По подразбиране 0.
pub async fn shop_markup() -> Result<f64, String> {
    let rows = query("SELECT `value` FROM setting WHERE `key` = 'shop_fx_markup'")
        .await
        .map_err(|e| e.to_string())?;
    Ok(rows
        .first()
        .and_then(|v| v.get("value"))
        .and_then(|x| x.as_str())
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(0.0))
}

/// Втората валута за показване (празен низ = изключена).
pub async fn shop_secondary_currency() -> Result<String, String> {
    let rows = query("SELECT `value` FROM setting WHERE `key` = 'shop_secondary_currency'")
        .await
        .map_err(|e| e.to_string())?;
    Ok(rows
        .first()
        .and_then(|v| v.get("value"))
        .and_then(|x| x.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("")
        .to_string())
}

/// Продажният курс за днес: ЕЦБ × (1 + надценка/100).
pub async fn sale_rate(code: &str) -> Result<f64, String> {
    let ecb = today_rate(code).await?;
    let markup = shop_markup().await?;
    Ok(ecb * (1.0 + markup / 100.0))
}

/// Курс към EUR за дата: най-новият запис ≤ датата. EUR = 1.0.
pub async fn rate_on(code: &str, date: &str) -> f64 {
    if code == "EUR" {
        return 1.0;
    }
    let rows = query(&format!(
        "SELECT rate, date FROM fx_rate WHERE currency_code = {} AND date <= {} \
         ORDER BY date DESC LIMIT 1",
        sq(code),
        sq(date)
    ))
    .await
    .unwrap_or_default();
    rows.first()
        .and_then(|v| v.get("rate"))
        .and_then(|x| x.as_f64())
        .unwrap_or(1.0)
}

/// Курс за днес — ако липсва запис за днес, опитва дневния импорт от ЕЦБ.
pub async fn today_rate(code: &str) -> Result<f64, String> {
    if code == "EUR" {
        return Ok(1.0);
    }
    let today = now_date().await?;
    let fresh = query(&format!(
        "SELECT date FROM fx_rate WHERE currency_code = {} AND date = {} LIMIT 1",
        sq(code),
        sq(&today)
    ))
    .await
    .map_err(|e| e.to_string())?;
    if fresh.is_empty() {
        let _ = import_ecb_rates(None).await;
    }
    Ok(rate_on(code, &today).await)
}

/// Дневна актуализация — извиква се от фоновия worker: ако няма курс за
/// днес, тегли дневния отчет на ЕЦБ.
pub async fn ensure_daily_rates() -> Result<(), String> {
    let today = now_date().await?;
    if today.is_empty() {
        return Ok(());
    }
    let rows = query("SELECT date FROM fx_rate ORDER BY date DESC LIMIT 1")
        .await
        .map_err(|e| e.to_string())?;
    let latest = rows
        .first()
        .and_then(|v| v.get("date"))
        .and_then(|x| x.as_str())
        .unwrap_or("");
    if latest < today.as_str() {
        import_ecb_rates(None).await?;
    }
    Ok(())
}

/// Тегли и записва курсовете от ЕЦБ. `date = None` → дневен отчет;
/// иначе — от 90-дневната история само за посочената дата.
pub async fn import_ecb_rates(date: Option<&str>) -> Result<usize, String> {
    let url = if date.is_some() {
        "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-hist-90d.xml"
    } else {
        "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml"
    };
    let body = reqwest::get(url)
        .await
        .map_err(|e| format!("ECB request failed: {}", e))?
        .text()
        .await
        .map_err(|e| format!("ECB read failed: {}", e))?;

    let parsed = parse_ecb_xml(&body);
    let mut count = 0usize;
    for (d, code, rate) in parsed.iter() {
        if let Some(target) = date {
            if d != target {
                continue;
            }
        }
        let rate_id = format!("fx_rate:{}_{}", code, d.replace('-', ""));
        query(&format!(
            "UPSERT type::record({}) SET currency_code = {}, date = {}, rate = {}",
            sq(&rate_id),
            sq(code),
            sq(d),
            rate
        ))
        .await
        .map_err(|e| e.to_string())?;
        count += 1;
    }
    if count > 0 {
        tracing::info!("fx: imported {} ECB rate(s)", count);
    }
    Ok(count)
}

/// Разбор на eurofxref XML без външни зависимости:
/// <Cube time='2026-01-15'><Cube currency='USD' rate='1.0567'/></Cube>
fn parse_ecb_xml(body: &str) -> Vec<(String, String, f64)> {
    let mut out = Vec::new();
    let mut current_date = String::new();
    for line in body.lines() {
        let line = line.trim();
        if let Some(pos) = line.find("time='").or_else(|| line.find("time=\"")) {
            let rest = &line[pos + 6..];
            if let Some(end) = rest.find(|c| c == '\'' || c == '"') {
                current_date = rest[..end].to_string();
            }
        }
        if current_date.is_empty() {
            continue;
        }
        let mut rest = line;
        while let Some(cpos) = rest.find("currency='").or_else(|| rest.find("currency=\"")) {
            let after = &rest[cpos + 10..];
            let code_end = match after.find(|c| c == '\'' || c == '"') {
                Some(i) => i,
                None => break,
            };
            let code = &after[..code_end];
            let tail = &after[code_end + 1..];
            let rate = if let Some(rpos) = tail.find("rate='").or_else(|| tail.find("rate=\"")) {
                let ra = &tail[rpos + 6..];
                match ra.find(|c| c == '\'' || c == '"') {
                    Some(i) => ra[..i].parse::<f64>().ok(),
                    None => None,
                }
            } else {
                None
            };
            if let Some(r) = rate {
                out.push((current_date.clone(), code.to_string(), r));
            }
            rest = tail;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::parse_ecb_xml;

    #[test]
    fn parse_ecb_daily_xml() {
        let xml = "<?xml version=\"1.0\"?>\n<Cubes>\n<Cube time='2026-01-15'>\n<Cube currency='USD' rate='1.0567'/>\n<Cube currency='GBP' rate='0.8456'/>\n</Cube>\n<Cube time='2026-01-14'>\n<Cube currency='USD' rate='1.0500'/>\n</Cube>\n</Cubes>";
        let parsed = parse_ecb_xml(xml);
        assert_eq!(parsed.len(), 3, "три курса");
        assert!(parsed.iter().any(|(d, c, r)| d == "2026-01-15" && c == "USD" && (*r - 1.0567).abs() < 1e-9));
        assert!(parsed.iter().any(|(_, c, _)| c == "GBP"));
    }

    #[test]
    fn parse_ecb_double_quotes() {
        let xml = "<Cube time=\"2026-01-15\"><Cube currency=\"CHF\" rate=\"0.9421\"/></Cube>";
        let parsed = parse_ecb_xml(xml);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].1, "CHF");
    }
}
