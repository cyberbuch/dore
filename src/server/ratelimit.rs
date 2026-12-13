#![cfg(feature = "server")]

//! In-memory rate limiting (sliding window) за публични ендпойнти —
//! login/register/валидиране на купон. Процес-локален: при няколко
//! инстанции зад load balancer лимитът е per-instance.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Window {
    hits: Vec<Instant>,
}

static LIMITS: OnceLock<Mutex<HashMap<String, Window>>> = OnceLock::new();

/// Регистрира опит за `key`. Връща `false`, ако лимитът е надхвърлен
/// (заявката трябва да се отхвърли).
pub fn hit(key: &str, max: usize, window: Duration) -> bool {
    let now = Instant::now();
    let mut map = LIMITS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let w = map.entry(key.to_string()).or_default();
    w.hits.retain(|t| now.duration_since(*t) < window);
    if w.hits.len() >= max {
        return false;
    }
    w.hits.push(now);
    // При много ключове — изчистваме старите, за да не расте безкрайно.
    if map.len() > 10_000 {
        map.retain(|_, v| v.hits.iter().any(|t| now.duration_since(*t) < window));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_up_to_max_then_blocks() {
        let key = format!("test:{}", std::process::id());
        for _ in 0..5 {
            assert!(hit(&key, 5, Duration::from_secs(60)));
        }
        assert!(!hit(&key, 5, Duration::from_secs(60)));
    }
}
