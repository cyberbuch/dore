#![cfg(feature = "server")]

//! Плъгини за куриерски интеграции. Всеки плъгин е модул тук и може
//! да се активира/деактивира от админ панела; настройките му се пазят
//! в таблица `setting` (ключове `plugin_<id>_*`).

pub mod boxnow;
pub mod econt;
pub mod oss;
pub mod speedy;

pub use crate::pages::admin_api::PluginInfo;

/// Регистърът на плъгините — нов куриер се добавя с един ред тук.
pub fn catalog_ids() -> Vec<&'static str> {
    vec!["econt", "speedy", "boxnow", "oss", "sms"]
}

pub fn plugin_name(id: &str) -> String {
    match id {
        "econt" => "Еконт".to_string(),
        "speedy" => "Speedy".to_string(),
        "boxnow" => "BoxNow".to_string(),
        "oss" => "OSS — ДДС в ЕС (VIES)".to_string(),
        "sms" => "SMS известия".to_string(),
        other => other.to_string(),
    }
}

pub async fn list_plugins() -> Result<Vec<PluginInfo>, String> {
    let mut out = Vec::new();
    for id in catalog_ids() {
        let enabled = crate::pages::admin_api::plugin_enabled(id).await?;
        out.push(PluginInfo {
            id: id.to_string(),
            name: plugin_name(id),
            enabled,
        });
    }
    Ok(out)
}

/// Разделя свободния адрес на име на улица и номер („ул. Витоша 10“ →
/// „Витоша“, „10“). Куриерите искат двете полета поотделно.
pub fn split_street(raw: &str) -> (String, String) {
    let mut name = raw.trim();
    for prefix in [
        "ул. ", "ул.", "Ул. ", "Ул.", "бул. ", "бул.", "Бул. ", "Бул.", "ж.к. ",
    ] {
        if let Some(rest) = name.strip_prefix(prefix) {
            name = rest.trim_start();
            break;
        }
    }
    let split_at = name
        .char_indices()
        .rev()
        .find(|(_, c)| !c.is_ascii_digit())
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(0);
    let (street, num) = name.split_at(split_at);
    (street.trim().to_string(), num.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_street_name_and_number() {
        assert_eq!(split_street("ул. Витоша 10"), ("Витоша".into(), "10".into()));
        assert_eq!(split_street("бул. Варна 3"), ("Варна".into(), "3".into()));
        assert_eq!(split_street("Несебър 12"), ("Несебър".into(), "12".into()));
        assert_eq!(split_street("Централна"), ("Централна".into(), "".into()));
    }
}
