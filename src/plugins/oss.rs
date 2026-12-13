//! Плъгин OSS — ДДС при продажби в ЕС (One Stop Shop) и VIES валидация.
//!
//! Когато е активиран, юридическите лица извън България могат да
//! въведат данъчен номер — той се проверява в VIES и при валиден
//! резултат фактурата се издава с нулево ДДС (обратно начисляне,
//! чл. 156 ЗДДС). Без валиден VIES продажбата се счита за българска
//! и се начислява ДДС 20%.
//!
//! VIES: REST край `…/vies/rest-api/ms/{държава}/vat/{номер}`.

use crate::models::BuyerInfo;
use crate::pages::admin_api::ViesResult;
use serde_json::Value;

const VIES_BASE: &str = "https://ec.europa.eu/taxation_customs/vies/rest-api/ms";

/// Проверява данъчен номер в VIES. Невалидният номер не е грешка —
/// връща `valid = false`.
pub async fn check_vies(country: &str, number: &str) -> Result<ViesResult, String> {
    let cc = country.trim().to_uppercase();
    let num: String = number
        .trim()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if cc.len() != 2 || !cc.chars().all(|c| c.is_ascii_alphabetic()) || num.is_empty() {
        return Err("err.vat_invalid".into());
    }

    let url = format!("{}/{}/vat/{}", VIES_BASE, cc, num);
    let response = reqwest::Client::new()
        .get(&url)
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("vies: заявката не стигна: {}", e);
            "err.vies_request"
        })?;
    if !response.status().is_success() {
        tracing::warn!("vies: HTTP {} от {}", response.status(), url);
        return Err("err.vies_request".into());
    }
    let body: Value = response.json().await.map_err(|_| "err.vies_request".to_string())?;
    Ok(ViesResult {
        valid: body.get("isValid").and_then(|v| v.as_bool()).unwrap_or(false),
        name: body
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        address: body
            .get("address")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        country: cc,
        number: num,
        date: body
            .get("requestDate")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
    })
}

/// Нулево ДДС: юридическо лице извън България с валиден VIES.
pub fn is_zero_vat(buyer: &Option<BuyerInfo>, vies_valid: Option<bool>) -> bool {
    match buyer {
        Some(b) if b.is_legal() => {
            let cc = b.country.as_deref().unwrap_or("BG").trim().to_uppercase();
            cc != "BG" && vies_valid == Some(true)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buyer(country: Option<&str>) -> Option<BuyerInfo> {
        Some(BuyerInfo {
            buyer_type: crate::models::BUYER_LEGAL.to_string(),
            company_name: Some("Firma GmbH".into()),
            country: country.map(|c| c.to_string()),
            ..Default::default()
        })
    }

    #[test]
    fn zero_vat_only_for_valid_foreign_company() {
        assert!(is_zero_vat(&buyer(Some("DE")), Some(true)));
        assert!(!is_zero_vat(&buyer(Some("DE")), Some(false)));
        assert!(!is_zero_vat(&buyer(Some("DE")), None));
        assert!(!is_zero_vat(&buyer(Some("BG")), Some(true)));
        assert!(!is_zero_vat(&buyer(None), Some(true)));
        assert!(!is_zero_vat(&None, Some(true)));
    }
}
