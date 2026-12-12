pub mod dict;

use dioxus::prelude::*;

const STORAGE_KEY: &str = "doshop_locale";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    Bg,
    En,
}

impl Locale {
    pub fn code(&self) -> &'static str {
        match self {
            Locale::Bg => "bg",
            Locale::En => "en",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Locale::Bg => "Български",
            Locale::En => "English",
        }
    }

    pub fn from_code(code: &str) -> Option<Locale> {
        match code {
            "bg" => Some(Locale::Bg),
            "en" => Some(Locale::En),
            _ => None,
        }
    }
}

/// Глобален избран език. При SSR е винаги Bg; реалната стойност се чете
/// от localStorage само в браузъра (в useEffect), за да не би хидратацията.
pub static LOCALE: GlobalSignal<Locale> = Signal::global(|| Locale::Bg);

pub fn locale() -> Locale {
    *LOCALE.peek()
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

/// Превежда съобщение, върнато от сървъра. Ако е ключ от речника —
/// превежда го; иначе го връща както е (напр. техническа грешка).
pub fn tr(message: &str) -> String {
    let translated = match locale() {
        Locale::Bg => dict::bg(message),
        Locale::En => dict::en(message),
    };
    match translated {
        Some(v) => v.to_string(),
        None => message.to_string(),
    }
}

/// Форматира сума в евро според текущия език (за използване в компоненти).
pub fn money(amount: f64) -> String {
    crate::models::format_money(amount, locale())
}

pub fn set_locale(loc: Locale) {
    *LOCALE.write() = loc;
    #[cfg(feature = "web")]
    {
        if let Some(w) = web_sys::window() {
            if let Ok(Some(storage)) = w.local_storage() {
                let _ = storage.set_item(STORAGE_KEY, loc.code());
            }
        }
    }
}

/// Прочита запазения език от браузъра. Само на клиента, само във фазата
/// след монтиране (извиква се от useEffect).
pub fn init_from_storage() {
    #[cfg(feature = "web")]
    {
        if let Some(w) = web_sys::window() {
            if let Ok(Some(storage)) = w.local_storage() {
                if let Ok(Some(code)) = storage.get_item(STORAGE_KEY) {
                    if let Some(loc) = Locale::from_code(&code) {
                        *LOCALE.write() = loc;
                        return;
                    }
                }
            }
            if let Some(lang) = w.navigator().language() {
                if let Some(loc) = Locale::from_code(&lang[..2.min(lang.len())]) {
                    *LOCALE.write() = loc;
                }
            }
        }
    }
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
    fn locale_roundtrip() {
        assert_eq!(Locale::from_code("bg"), Some(Locale::Bg));
        assert_eq!(Locale::from_code("en"), Some(Locale::En));
        assert_eq!(Locale::from_code("fr"), None);
    }
}
