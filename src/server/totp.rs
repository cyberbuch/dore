#![cfg(feature = "server")]

//! TOTP (RFC 6238) — еднократни кодове за 2FA в админката.
//! HMAC-SHA1, 6 цифри, стъпка 30 s, допуск ±1 стъпка.

use hmac::{Hmac, Mac};
use sha1::Sha1;

const BASE32_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Нов секрет (base32, без паддинг) — 20 случайни байта.
pub fn generate_secret() -> String {
    let material = crate::models::random_alnum(32);
    base32_encode(material.as_bytes())
}

fn base32_encode(data: &[u8]) -> String {
    let mut out = String::new();
    let mut buffer: u32 = 0;
    let mut bits = 0;
    for byte in data {
        buffer = (buffer << 8) | *byte as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(BASE32_ALPHABET[((buffer >> bits) & 0x1f) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(BASE32_ALPHABET[((buffer << (5 - bits)) & 0x1f) as usize] as char);
    }
    out
}

fn base32_decode(secret: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits = 0;
    for c in secret.trim().to_uppercase().chars() {
        if let Some(idx) = BASE32_ALPHABET.iter().position(|&a| a as char == c) {
            buffer = (buffer << 5) | idx as u32;
            bits += 5;
            if bits >= 8 {
                bits -= 8;
                out.push(((buffer >> bits) & 0xff) as u8);
            }
        }
    }
    out
}

fn hotp(key: &[u8], counter: u64) -> String {
    let mut mac = Hmac::<Sha1>::new_from_slice(key).expect("HMAC приема всякакъв ключ");
    mac.update(&counter.to_be_bytes());
    let out = mac.finalize().into_bytes();
    let offset = (out[out.len() - 1] & 0x0f) as usize;
    let bin = ((out[offset] as u32 & 0x7f) << 24)
        | ((out[offset + 1] as u32) << 16)
        | ((out[offset + 2] as u32) << 8)
        | (out[offset + 3] as u32);
    format!("{:06}", bin % 1_000_000)
}

/// Валидира 6-цифрения код срещу секрета (текущ и съседните 30-секундни стъпки).
pub fn verify(secret: &str, code: &str) -> bool {
    let key = match base32_decode(secret) {
        k if k.is_empty() => return false,
        k => k,
    };
    let code = code.trim();
    if code.len() != 6 || !code.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let counter = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 30)
        .unwrap_or(0) as i64;
    (-1..=1).any(|drift| hotp(&key, (counter + drift) as u64) == code)
}

/// URI за пълно въвеждане в приложение като Google Authenticator.
pub fn provisioning_uri(email: &str, secret: &str) -> String {
    format!(
        "otpauth://totp/DoShop:{}?secret={}&issuer=DoShop",
        email, secret
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now_counter() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() / 30)
            .unwrap_or(0)
    }

    #[test]
    fn hotp_matches_rfc6238_vector() {
        // RFC 6238 тестов вектор: секрет "12345678901234567890" (ASCII),
        // T=59 → counter 1 → код 94287082 (8 цифри); нашият hotp дава 6 от него.
        let key = b"12345678901234567890";
        assert_eq!(hotp(key, 1), "287082");
    }

    #[test]
    fn verify_accepts_current_window_and_rejects_garbage() {
        let secret = generate_secret();
        let decoded = base32_decode(&secret);
        assert!(verify(&secret, &hotp(&decoded, now_counter())));
        assert!(!verify(&secret, "abc123"));
        assert!(!verify("", "123456"));
    }
}
