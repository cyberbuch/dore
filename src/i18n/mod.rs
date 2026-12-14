pub mod dict;

use dioxus::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    Bg,
    En,
}

impl Locale {
    pub fn label(&self) -> &'static str {
        match self {
            Locale::Bg => "Български",
            Locale::En => "English",
        }
    }

    #[cfg(test)]
    pub fn from_code(code: &str) -> Option<Locale> {
        match code {
            "bg" => Some(Locale::Bg),
            "en" => Some(Locale::En),
            _ => None,
        }
    }
}

/// Глобален избран език. Източникът на истина е URL-ът: `/en/...` е
/// английската версия, всичко друго — българската. Това дава SSR на правилния
/// език и различни, индексируеми URL-и за hreflang.
pub static LOCALE: GlobalSignal<Locale> = Signal::global(|| Locale::Bg);

pub fn locale() -> Locale {
    *LOCALE.peek()
}

/// Локал от пътя на URL.
pub fn locale_for_path(path: &str) -> Locale {
    match path.split('/').nth(1) {
        Some("en") => Locale::En,
        _ => Locale::Bg,
    }
}

/// Прилага локала от пътя на URL, само ако се различава — икономично писане
/// по време на рендериране (без зацикляне).
pub fn apply_path(path: &str) {
    let loc = locale_for_path(path);
    if locale() != loc {
        *LOCALE.write() = loc;
    }
}

/// Вътрешен URL в текущия език ( `/products` → `/en/products` на английски).
pub fn url(path: &str) -> String {
    match locale() {
        Locale::En => {
            if path == "/" {
                "/en".to_string()
            } else {
                format!("/en{}", path)
            }
        }
        Locale::Bg => path.to_string(),
    }
}

/// Базов URL на сайта за canonical/hreflang. На клиента — origin от
/// браузъра, на сървъра — PUBLIC_BASE_URL.
pub fn site_base() -> String {
    #[cfg(feature = "web")]
    {
        if let Some(w) = web_sys::window() {
            if let Ok(origin) = w.location().origin() {
                if !origin.is_empty() && origin != "null" {
                    return origin;
                }
            }
        }
    }
    std::env::var("PUBLIC_BASE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8091".to_string())
        .trim_end_matches('/')
        .to_string()
}

/// Валута на продажбата и курс към EUR (ROADMAP 2.8). Записите са в EUR;
/// това е само показване — при EUR курсът е 1.0.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShopFx {
    pub currency: String,
    pub rate: f64,
    /// Втора валута за показване (празен низ = изключена).
    pub secondary: String,
    pub secondary_rate: f64,
}

pub static SHOP_FX: GlobalSignal<ShopFx> = Signal::global(|| ShopFx {
    currency: "EUR".to_string(),
    rate: 1.0,
    secondary: String::new(),
    secondary_rate: 0.0,
});

pub fn shop_fx() -> ShopFx {
    // read() (не peek) — регистрира абонамент, за да се прерисува при смяна.
    SHOP_FX.read().clone()
}

pub fn set_shop_fx(fx: ShopFx) {
    *SHOP_FX.write() = fx;
}

/// Регистрира компонента като абонат на езика — извиква се в тялото на
/// компонент, който чертае преведен текст, за да се прерисува при смяна.
pub fn subscribe() {
    let _ = LOCALE.read();
}

/// Превод по ключ за текущия език. Липсващ ключ фолбек-ва на английски,
/// а ако и там го няма — връща самия ключ (видно е при разработка).
pub fn t(key: &'static str) -> &'static str {
    let translated = match locale() {
        Locale::Bg => dict::bg(key),
        Locale::En => dict::en(key),
    };
    translated
        .or_else(|| dict::en(key))
        .unwrap_or(key)
}

/// Превежда съобщение, върнато от сървъра. Клиентът обикновено обгражда
/// грешката с „error running server function: …“ — извличаме ключ `err.*`
/// (или който и да е ключ от речника) и превеждаме него; ако няма ключ,
/// връщаме текста както е.
pub fn tr(message: &str) -> String {
    if let Some(key) = embedded_key(message) {
        return t(key).to_string();
    }
    let translated = match locale() {
        Locale::Bg => dict::bg(message),
        Locale::En => dict::en(message),
    };
    match translated {
        Some(v) => v.to_string(),
        None => message.to_string(),
    }
}

fn embedded_key(message: &str) -> Option<&'static str> {
    dict::KEYS.iter().copied().find(|k| message.contains(k))
}

/// Форматира сума в евро според текущия език (за използване в компоненти).
pub fn money(amount: f64) -> String {
    let fx = shop_fx();
    let primary = if fx.currency == "EUR" {
        crate::models::format_money(amount, locale())
    } else {
        // Продажна валута: сумата в евро × дневния курс.
        let converted = amount * fx.rate;
        let raw = format!("{:.2}", converted);
        let formatted = match locale() {
            Locale::Bg => raw.replace('.', ","),
            Locale::En => raw,
        };
        format!("{} {}", formatted, fx.currency)
    };
    // Втора валута (ако е зададена и различна): сумата в скоби.
    if fx.secondary.is_empty() || fx.secondary == fx.currency || fx.secondary_rate <= 0.0 {
        return primary;
    }
    let converted = amount * fx.secondary_rate;
    let raw = format!("{:.2}", converted);
    let formatted = match locale() {
        Locale::Bg => raw.replace('.', ","),
        Locale::En => raw,
    };
    format!("{} ({} {})", primary, formatted, fx.secondary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_both_translations() {
        for key in dict::KEYS {
            assert!(dict::bg(key).is_some(), "липсва BG превод за {}", key);
            assert!(dict::en(key).is_some(), "липсва EN превод за {}", key);
        }
    }

    #[test]
    fn extract_embedded_key_finds_err_key() {
        let msg = "error running server function: err.already_paid (details: None)";
        assert_eq!(embedded_key(msg), Some("err.already_paid"));
        assert_eq!(embedded_key("грозна техническа грешка"), None);
    }

    #[test]
    fn locale_roundtrip() {
        assert_eq!(Locale::from_code("bg"), Some(Locale::Bg));
        assert_eq!(Locale::from_code("en"), Some(Locale::En));
        assert_eq!(Locale::from_code("fr"), None);
    }

    #[test]
    fn locale_comes_from_the_url_path() {
        assert_eq!(locale_for_path("/"), Locale::Bg);
        assert_eq!(locale_for_path("/products"), Locale::Bg);
        assert_eq!(locale_for_path("/admin/orders"), Locale::Bg);
        assert_eq!(locale_for_path("/en"), Locale::En);
        assert_eq!(locale_for_path("/en/products"), Locale::En);
        assert_eq!(locale_for_path("/en/products/abc-1"), Locale::En);
    }
}
