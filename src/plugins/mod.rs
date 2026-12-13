#![cfg(feature = "server")]

//! Плъгини за куриерски интеграции. Всеки плъгин е модул тук и може
//! да се активира/деактивира от админ панела; настройките му се пазят
//! в таблица `setting` (ключове `plugin_<id>_*`).

pub mod econt;

pub use crate::pages::admin_api::PluginInfo;

/// Регистърът на плъгините — нов куриер се добавя с един ред тук.
pub fn catalog_ids() -> Vec<&'static str> {
    vec!["econt"]
}

pub fn plugin_name(id: &str) -> String {
    match id {
        "econt" => "Еконт".to_string(),
        other => other.to_string(),
    }
}

pub async fn list_plugins() -> Result<Vec<PluginInfo>, String> {
    let mut out = Vec::new();
    for id in catalog_ids() {
        let enabled = crate::pages::admin_api::plugin_enabled(id).await?;
        out.push(PluginInfo {
            id: id.to_string(),
            name: plugin_name(id).to_string(),
            enabled,
        });
    }
    Ok(out)
}
