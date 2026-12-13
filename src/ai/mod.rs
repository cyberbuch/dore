#![cfg(feature = "server")]

//! AI плъгин — SEO текстове и превод на продуктите.
//!
//! Доставчици (OpenAI-съвместим chat/completions API):
//!   - Mistral AI:  https://api.mistral.ai/v1, модел mistral-large-latest
//!   - LongCat AI:  https://api.longcat.chat/openai/v1, модел LongCat-Flash-Chat
//! Настройките се пазят в базата (`ai_provider`, `ai_api_key`, `ai_model`).

pub mod extract;

use crate::pages::admin_api::{AiSettings, SeoResult};
use serde_json::{json, Value};

const MISTRAL_BASE: &str = "https://api.mistral.ai/v1";
const MISTRAL_MODEL: &str = "mistral-large-latest";
const LONGCAT_BASE: &str = "https://api.longcat.chat/openai/v1";
const LONGCAT_MODEL: &str = "LongCat-Flash-Chat";

impl AiSettings {
    fn base_url(&self) -> &'static str {
        match self.provider.as_str() {
            "longcat" => LONGCAT_BASE,
            _ => MISTRAL_BASE,
        }
    }

    fn default_model(&self) -> &'static str {
        match self.provider.as_str() {
            "longcat" => LONGCAT_MODEL,
            _ => MISTRAL_MODEL,
        }
    }

    fn model(&self) -> String {
        let trimmed = self.model.trim();
        if trimmed.is_empty() {
            self.default_model().to_string()
        } else {
            trimmed.to_string()
        }
    }
}

/// Извиква модела и връща текстовия отговор.
pub async fn complete(
    settings: &AiSettings,
    system: &str,
    user: &str,
) -> Result<String, String> {
    if settings.api_key.trim().is_empty() {
        return Err("err.ai_not_configured".into());
    }
    let url = format!("{}/chat/completions", settings.base_url());
    let payload = json!({
        "model": settings.model(),
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user},
        ],
        "temperature": 0.3,
    });
    let response = reqwest::Client::new()
        .post(&url)
        .bearer_auth(settings.api_key.trim())
        .json(&payload)
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("ai: заявката не стигна до {}: {}", url, e);
            "err.ai_request"
        })?;
    let status = response.status();
    let body: Value = response.json().await.map_err(|_| "err.ai_request".to_string())?;
    if !status.is_success() {
        tracing::warn!("ai: HTTP {} от {} → {:?}", status, url, body);
        return Err("err.ai_error".into());
    }
    body.pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "err.ai_error".to_string())
}

/// Тества ключа с минимален промпт.
pub async fn test_key(settings: &AiSettings) -> Result<String, String> {
    let answer = complete(settings, "Отговори само с OK.", "Тест").await?;
    Ok(answer)
}

fn parse_seo(raw: &str) -> SeoResult {
    let mut result = SeoResult::default();
    for line in raw.lines() {
        let line = line.trim();
        let (key, value) = match line.split_once(':') {
            Some((k, v)) => (k.trim().to_lowercase(), v.trim().to_string()),
            None => continue,
        };
        match key.as_str() {
            "title" | "заглавие" => result.title = value,
            "description" | "описание" => result.description = value,
            "keywords" | "ключови" => result.keywords = value,
            _ => {}
        }
    }
    result
}

/// Генерира SEO заглавие, описание и ключови думи за продукт.
pub async fn generate_seo(
    settings: &AiSettings,
    lang: &str,
    name: &str,
    description: &str,
    category: &str,
) -> Result<SeoResult, String> {
    let system = format!(
        "Ти си SEO специалист за електронен магазин. Отговори СТРОГО във форматирoved текст \
         с три реда, без допълнителни коментари:\n\
         title: <заглавие до 60 символа>\n\
         description: <описание до 160 символа>\n\
         keywords: <ключови думи через запетая>\n\
         Език на отговора: {}.",
        lang
    );
    let user = format!(
        "Продукт: {}\nОписание: {}\nКатегория: {}\n\
         Създай SEO заглавие, мета описание и ключови думи.",
        name,
        description,
        category
    );
    let raw = complete(settings, &system, &user).await?;
    Ok(parse_seo(&raw))
}

/// Превежда текст в дадения език (BG/EN).
pub async fn translate(
    settings: &AiSettings,
    lang: &str,
    name: &str,
    description: &str,
) -> Result<(String, String), String> {
    let system = format!(
        "Ти си професионален преводач на търговски текстове. Отговори СТРОГО с два реда:\n\
         name: <превод на името>\n\
         description: <превод на описанието>\n\
         Език на отговора: {}.",
        lang
    );
    let user = format!("Име: {}\nОписание: {}", name, description);
    let raw = complete(settings, &system, &user).await?;
    let mut name_out = String::new();
    let mut desc_out = String::new();
    for line in raw.lines() {
        if let Some((key, value)) = line.split_once(':') {
            match key.trim().to_lowercase().as_str() {
                "name" | "име" => name_out = value.trim().to_string(),
                "description" | "описание" => desc_out = value.trim().to_string(),
                _ => {}
            }
        }
    }
    Ok((name_out, desc_out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_seo_lines() {
        let raw = "title: Обувки Runner\n_description: Леки маратонки, 2 цвята.\nkeywords: обувки, маратонки";
        // тестваме с нормализиране на долната черта
        let raw = raw.replace('_', " ");
        let seo = parse_seo(&raw);
        assert_eq!(seo.title, "Обувки Runner");
        assert_eq!(seo.description, "Леки маратонки, 2 цвята.");
        assert_eq!(seo.keywords, "обувки, маратонки");
    }

    #[test]
    fn defaults_to_mistral() {
        let settings = AiSettings::default();
        assert_eq!(settings.base_url(), MISTRAL_BASE);
        assert_eq!(settings.model(), MISTRAL_MODEL);
    }
}
