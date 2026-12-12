#![cfg(feature = "server")]

/// Ескейпва стойност за безопасно вмъкване в SurrealQL.
pub fn sq(value: &str) -> String {
    format!("'{}'", value.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// Ескейпва optional стойност — връща NONE или ескейпнат string.
/// Празни низове се третират като None.
pub fn sq_opt(value: &Option<String>) -> String {
    match value {
        Some(v) if !v.trim().is_empty() => sq(v),
        _ => "NONE".to_string(),
    }
}

/// Ескейпва f64 — предпазва от NaN/Infinity injection.
pub fn sq_f64(value: f64) -> String {
    if value.is_finite() {
        value.to_string()
    } else {
        "0.0".to_string()
    }
}

pub fn sq_f64_opt(value: &Option<f64>) -> String {
    match value {
        Some(v) => sq_f64(*v),
        None => "NONE".to_string(),
    }
}

/// Ескейпва цяло число (суми в стотинки, количества).
pub fn sq_i64(value: i64) -> String {
    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sq_simple() {
        assert_eq!(sq("hello"), "'hello'");
    }

    #[test]
    fn test_sq_with_quote() {
        assert_eq!(sq("it's"), "'it\\'s'");
    }

    #[test]
    fn test_sq_injection_attempt() {
        let escaped = sq("'); DROP TABLE user; --");
        assert_eq!(escaped, "'\\'); DROP TABLE user; --'");
        assert!(escaped.starts_with("'\\'"));
        assert!(escaped.ends_with("'"));
    }

    #[test]
    fn test_sq_opt_empty_is_none() {
        assert_eq!(sq_opt(&Some("".into())), "NONE");
        assert_eq!(sq_opt(&None), "NONE");
        assert_eq!(sq_opt(&Some("x".into())), "'x'");
    }

    #[test]
    fn test_sq_f64_non_finite() {
        assert_eq!(sq_f64(f64::NAN), "0.0");
        assert_eq!(sq_f64(f64::INFINITY), "0.0");
        assert_eq!(sq_f64(123.45), "123.45");
    }
}
