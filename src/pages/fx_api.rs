use dioxus::prelude::*;

// Мулти-валута (ROADMAP 2.8): дневни ЕЦБ курсове и валута на продажбата.

/// За витрината — публично (показва се на всеки).
#[server]
pub async fn get_shop_fx() -> Result<crate::i18n::ShopFx, ServerFnError> {
    let currency = crate::server::fx::shop_currency()
        .await
        .map_err(ServerFnError::new)?;
    let rate = crate::server::fx::sale_rate(&currency).await.unwrap_or(1.0);
    let secondary = crate::server::fx::shop_secondary_currency()
        .await
        .unwrap_or_default();
    let secondary_rate = if secondary.is_empty() || secondary == currency {
        0.0
    } else {
        crate::server::fx::sale_rate(&secondary)
            .await
            .unwrap_or(1.0)
    };
    Ok(crate::i18n::ShopFx {
        currency,
        rate,
        secondary,
        secondary_rate,
    })
}

/// Наличните валути за избор — тези с импортиран курс.
#[server]
pub async fn fx_currencies(token: String) -> Result<Vec<String>, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_admin(&token).await?;
    let rows = query("SELECT currency_code, date FROM fx_rate ORDER BY date ASC")
        .await
        .map_err(ServerFnError::new)?;
    let mut out: Vec<String> = Vec::new();
    for r in rows.iter() {
        if let Some(code) = r.get("currency_code").and_then(|x| x.as_str()) {
            if code != "EUR" && !out.iter().any(|c| c == code) {
                out.push(code.to_string());
            }
        }
    }
    Ok(out)
}

/// Ръчен импорт на дневни/исторически ЕЦБ курсове (само админ).
#[server]
pub async fn import_ecb_rates(
    token: String,
    date: Option<String>,
) -> Result<usize, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    let d = date.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty());
    crate::server::fx::import_ecb_rates(d)
        .await
        .map_err(ServerFnError::new)
}

/// Задава валутата на продажбата и надценката за валутен риск (само админ).
#[server]
pub async fn save_shop_currency(
    token: String,
    currency: String,
    markup: f64,
) -> Result<(), ServerFnError> {
    use crate::db::transaction;
    use crate::pages::invoice_api::upsert_setting;

    crate::server::guard::require_admin(&token).await?;
    let currency = currency.trim().to_uppercase();
    if currency.is_empty() || markup < 0.0 || markup > 100.0 {
        return Err(ServerFnError::new("err.validation"));
    }
    let markup = (markup * 100.0).round() / 100.0;
    transaction(vec![
        upsert_setting("shop_currency", &currency),
        upsert_setting("shop_fx_markup", &format!("{:.2}", markup)),
    ])
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(
        &token,
        "settings.currency",
        "",
        &format!("{} +{}%", currency, markup),
    )
    .await;
    Ok(())
}

/// Втората валута за показване (само админ).
#[server]
pub async fn save_shop_secondary(token: String, currency: String) -> Result<(), ServerFnError> {
    use crate::db::transaction;
    use crate::pages::invoice_api::upsert_setting;

    crate::server::guard::require_admin(&token).await?;
    let code = currency.trim().to_uppercase();
    if !code.is_empty() && !code.chars().all(|c| c.is_ascii_alphabetic()) || code.len() != 3 && !code.is_empty()
    {
        return Err(ServerFnError::new("err.validation"));
    }
    transaction(vec![upsert_setting(
        "shop_secondary_currency",
        if code.is_empty() { "" } else { &code },
    )])
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(
        &token,
        "settings.fx_secondary",
        "",
        if code.is_empty() { "off" } else { &code },
    )
    .await;
    Ok(())
}

/// Надценката за валутен риск (само админ) — за формата.
#[server]
pub async fn fx_markup(token: String) -> Result<f64, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    Ok(crate::server::fx::shop_markup()
        .await
        .map_err(ServerFnError::new)?)
}
