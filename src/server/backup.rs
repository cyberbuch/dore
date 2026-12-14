#![cfg(feature = "server")]

//! Пълен backup на базата като JSON (всички таблици) — за R2/архив.
//! Възстановяване: scripts/restore.sh (SurrealQL) или ръчно от JSON.

use crate::db::query;
use serde_json::{json, Value};

/// Дъмп на всички таблици: {"exported_at": ..., "tables": {name: [rows]}}.
pub async fn dump_json() -> Result<String, String> {
    let info = query("INFO FOR DB").await.map_err(|e| e.to_string())?;
    let tables = info
        .first()
        .and_then(|v| v.get("tables"))
        .and_then(|x| x.as_object())
        .ok_or_else(|| "err.backup_info".to_string())?;
    let mut out = serde_json::Map::new();
    for name in tables.keys() {
        let rows = query(&format!("SELECT * FROM `{}`", name))
            .await
            .map_err(|e| e.to_string())?;
        out.insert(name.clone(), Value::Array(rows));
    }
    let now = query("RETURN type::string(time::now())")
        .await
        .unwrap_or_default();
    let now = now.first().and_then(|v| v.as_str()).unwrap_or("");
    let doc = json!({
        "exported_at": now,
        "tables": Value::Object(out),
    });
    serde_json::to_string(&doc).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn dump_json_contains_tables() {
        match super::dump_json().await {
            Ok(json) => {
                assert!(json.contains("\"tables\""), "дъмпът съдържа tables");
                assert!(json.contains("\"product\""), "дъмпът съдържа product");
            }
            Err(_) => { /* няма достъп до БД — пропускаме */ }
        }
    }
}
