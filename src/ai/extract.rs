//! Извличане на данни от етикет/документ (снимка или PDF) с AI.
//!
//! Плъгинът е универсален: типът документ се избира от админа
//! (храна, хранителна добавка, храна за домашни любимци, машина/инструмент,
//! друг) и моделят връща структуриран JSON — само полета, които реално са
//! налични в документа. Изображенията се изпращат като data URL, PDF-ът —
//! като документ (при поддръжка от модела).

use crate::pages::admin_api::AiSettings;
use serde_json::{json, Value};

pub const MAX_DOCUMENT_BYTES: usize = 10 * 1024 * 1024;

pub struct ExtractionRequest {
    /// food | supplement | pet | machine | other
    pub kind: String,
    /// bg | en — език на извлечените данни
    pub lang: String,
    pub file_name: String,
    pub content_type: String,
    pub data_base64: String,
}

fn kind_label(kind: &str, lang: &str) -> &'static str {
    let bg = lang == "bg";
    match kind {
        "food" => {
            if bg {
                "хранителен продукт"
            } else {
                "food product"
            }
        }
        "supplement" => {
            if bg {
                "хранителна добавка"
            } else {
                "food supplement"
            }
        }
        "pet" => {
            if bg {
                "храна за домашни любимци"
            } else {
                "pet food"
            }
        }
        "machine" => {
            if bg {
                "машина или инструмент"
            } else {
                "machine or tool"
            }
        }
        _ => {
            if bg {
                "продукт или документ"
            } else {
                "product or document"
            }
        }
    }
}

/// Системен промпт според типа документ — какво да се извлече.
fn system_prompt(kind: &str, lang: &str) -> String {
    let language = if lang == "bg" {
        "български"
    } else {
        "английски"
    };
    let common = format!(
        "Извличаш данни от етикет или технически документ. \
         Отговори СТРОГО с един JSON обект, без допълнителен текст. \
         Всички текстови стойности са на {language}. \
         Включи само ключове с непразни стойности; липсващите ключове НЕ включвай. \
         Единиците запазвай като са в документа."
    );
    let fields = match kind {
        "food" => {
            "Ключове: product_name, ingredients, allergens, net_weight, \
             nutritional_values (обект, напр. energy, fat, carbs, protein, salt), \
             manufacturer, country, batch, best_before, storage_conditions, \
             usage_instructions."
        }
        "supplement" => {
            "Ключове: product_name, ingredients, active_ingredients (обект с дози), \
             net_weight, serving_size, daily_dose, allergens, warnings, \
             manufacturer, batch, best_before, storage_conditions."
        }
        "pet" => {
            "Ключове: product_name, species (напр. cat/dog), ingredients, \
             additives, analytical_constituents (обект, напр. protein, fat, fibre, ash), \
             net_weight, feeding_guidelines, manufacturer, batch, best_before, \
             storage_conditions."
        }
        "machine" => {
            "Ключове: product_name, model, brand, power, voltage, weight, \
             dimensions, material, color, functions, warranty, manufacturer, \
             country, safety_notes."
        }
        _ => {
            "Ключове: product_name, description, ingredients_or_material, \
             specifications (обект), net_weight, dimensions, manufacturer, \
             country, batch, best_before, usage_instructions, warnings."
        }
    };
    format!("{common}\n{fields}")
}

/// Извлича структурирани данни от снимка/PDF и връща JSON текст.
pub async fn extract(
    settings: &AiSettings,
    request: ExtractionRequest,
) -> Result<String, String> {
    if settings.api_key.trim().is_empty() {
        return Err("err.ai_not_configured".into());
    }
    let bytes = decode_base64(&request.data_base64)?;
    if bytes.is_empty() {
        return Err("err.ai_document_empty".into());
    }
    if bytes.len() > MAX_DOCUMENT_BYTES {
        return Err("err.ai_document_too_large".into());
    }

    let mime = request
        .content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let is_pdf = mime == "application/pdf" || request.file_name.to_lowercase().ends_with(".pdf");
    let is_image = mime.starts_with("image/");

    let user_message = if is_image {
        json!({
            "type": "text",
            "text": format!(
                "Документът е {}. Извлечи данните му според инструкциите.",
                kind_label(&request.kind, &request.lang)
            )
        })
    } else if is_pdf {
        json!({
            "type": "text",
            "text": format!(
                "Документът (PDF) е {}. Извлечи данните му според инструкциите.",
                kind_label(&request.kind, &request.lang)
            )
        })
    } else {
        return Err("err.ai_document_type".into());
    };

    let media = if is_image {
        let data_url = format!("data:{};base64,{}", mime, request.data_base64);
        json!({"type": "image_url", "image_url": {"url": data_url}})
    } else {
        let data_url = format!("data:application/pdf;base64,{}", request.data_base64);
        json!({"type": "document_url", "document_url": {"url": data_url}})
    };

    let payload = json!({
        "model": settings.model(),
        "messages": [
            {"role": "system", "content": system_prompt(&request.kind, &request.lang)},
            {"role": "user", "content": [user_message, media]}
        ],
        "temperature": 0.2,
        "response_format": {"type": "json_object"},
    });

    let response = reqwest::Client::new()
        .post(format!("{}/chat/completions", settings.base_url()))
        .bearer_auth(settings.api_key.trim())
        .json(&payload)
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("ai extract: заявката не стигна: {}", e);
            "err.ai_request"
        })?;
    let status = response.status();
    let body: Value = response.json().await.map_err(|_| "err.ai_request".to_string())?;
    if !status.is_success() {
        tracing::warn!("ai extract: HTTP {} → {:?}", status, body);
        return Err("err.ai_error".into());
    }
    let content = body
        .pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "err.ai_error".to_string())?;
    let parsed = parse_json_object(content)?;
    Ok(parsed.to_string())
}

fn decode_base64(value: &str) -> Result<Vec<u8>, String> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(value.as_bytes())
        .map_err(|_| "err.ai_document_data".to_string())
}

/// Опита се да се извлече JSON обект от отговора (допуска ```json блок).
fn parse_json_object(text: &str) -> Result<Value, String> {
    let trimmed = text.trim();
    let json_part = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .and_then(|rest| rest.strip_suffix("```"))
        .unwrap_or(trimmed);
    let start = json_part.find('{').ok_or_else(|| "err.ai_error".to_string())?;
    let end = json_part.rfind('}').ok_or_else(|| "err.ai_error".to_string())?;
    serde_json::from_str(&json_part[start..=end]).map_err(|_| "err.ai_error".to_string())
}

/// Съкращава JSON-а до текстов блок за описание на продукта.
pub fn format_as_text(value: &Value, lang: &str) -> String {
    crate::models::label_as_text(value, lang)
}

fn scalar(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_from_markdown_fence() {
        let raw = "```json\n{\"product_name\": \"Крушка\", \"net_weight\": \"0.5 л\"}\n```";
        let parsed = parse_json_object(raw).expect("json");
        assert_eq!(parsed["net_weight"], "0.5 л");
    }

    #[test]
    fn formats_nested_and_arrays() {
        let value: Value = serde_json::json!({
            "product_name": "Котешка храна",
            "analytical_constituents": {"protein": "32%", "fat": "12%"},
            "warnings": ["Да не се съхранява на слънце"]
        });
        let text = format_as_text(&value, "bg");
        assert!(!text.contains("Съставки"));
        assert!(text.contains("Аналитичен състав:"));
        assert!(text.contains("protein: 32%"));
        assert!(text.contains("fat: 12%"));
        assert!(text.contains("Предупреждения: Да не се съхранява на слънце"));
    }
}
