//! Българска валидация на идентификатори: ЕИК/БУЛСТАТ (контролна цифра) и
//! данъчен номер по ДДС. Връща ключове от речника за превод.

/// ЕИК/БУЛСТАТ — 9 или 13 цифри с проверка на контролната цифра.
pub fn validate_eik(eik: &str) -> Result<(), &'static str> {
    let eik = eik.trim();
    if eik.is_empty() {
        return Err("err.eik_required");
    }
    if !eik.chars().all(|c| c.is_ascii_digit()) {
        return Err("err.eik_invalid");
    }

    let digits: Vec<u32> = eik.chars().map(|c| c.to_digit(10).unwrap()).collect();

    match digits.len() {
        9 => {
            if checksum9(&digits[..8]) != digits[8] {
                return Err("err.eik_checksum");
            }
        }
        13 => {
            if checksum13(&digits[..12]) != digits[12] {
                return Err("err.eik_checksum");
            }
        }
        _ => return Err("err.eik_invalid"),
    }
    Ok(())
}

fn checksum9(d: &[u32]) -> u32 {
    let weights = [1, 2, 3, 4, 5, 6, 7, 8];
    let sum: u32 = d.iter().zip(weights).map(|(x, w)| x * w).sum();
    let r = sum % 11;
    if r < 10 {
        return r;
    }
    let weights2 = [3, 4, 5, 6, 7, 8, 9, 10];
    let sum2: u32 = d.iter().zip(weights2).map(|(x, w)| x * w).sum();
    let r2 = sum2 % 11;
    if r2 < 10 {
        r2
    } else {
        0
    }
}

fn checksum13(d: &[u32]) -> u32 {
    let weights = [2, 7, 3, 5, 6, 4, 8, 9, 10, 11, 12, 13];
    let sum: u32 = d.iter().zip(weights).map(|(x, w)| x * w).sum();
    let r = sum % 11;
    if r < 10 {
        return r;
    }
    let weights2 = [4, 9, 5, 7, 8, 6, 10, 11, 12, 13, 14, 15];
    let sum2: u32 = d.iter().zip(weights2).map(|(x, w)| x * w).sum();
    let r2 = sum2 % 11;
    if r2 < 10 {
        r2
    } else {
        0
    }
}

/// Данъчен номер по ДДС. За България: `BG` + 9 или 10 цифри (9-цифрените
/// минават и през контрола на ЕИК). Други ЕС формати — лека проверка.
/// Празно е допустимо (полето е по желание).
pub fn validate_vat_number(vat: &str) -> Result<(), &'static str> {
    let vat: String = vat
        .trim()
        .to_uppercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if vat.is_empty() {
        return Ok(());
    }

    if let Some(rest) = vat.strip_prefix("BG") {
        if !rest.chars().all(|c| c.is_ascii_digit()) || !(rest.len() == 9 || rest.len() == 10) {
            return Err("err.vat_invalid");
        }
        if rest.len() == 9 {
            validate_eik(rest).map_err(|_| "err.vat_invalid")?;
        }
        return Ok(());
    }

    // Лека ЕС проверка: 2 главни букви + 8..12 алфанумерични.
    let bytes = vat.as_bytes();
    let ok = bytes.len() >= 10
        && bytes.len() <= 14
        && bytes[0].is_ascii_uppercase()
        && bytes[1].is_ascii_uppercase()
        && bytes[2..].iter().all(|b| b.is_ascii_alphanumeric());
    if !ok {
        return Err("err.vat_invalid");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eik9_valid() {
        assert!(validate_eik("123456786").is_ok());
    }

    #[test]
    fn eik9_bad_checksum() {
        assert!(validate_eik("123456781").is_err());
    }

    #[test]
    fn eik_wrong_length() {
        assert!(validate_eik("12345678").is_err());
        assert!(validate_eik("1234567890").is_err());
    }

    #[test]
    fn eik13_valid() {
        assert!(validate_eik("1750728880038").is_ok());
    }

    #[test]
    fn vat_bg_valid() {
        assert!(validate_vat_number("BG123456786").is_ok());
        assert!(validate_vat_number("bg 1234567890").is_ok());
    }

    #[test]
    fn vat_bg_bad() {
        assert!(validate_vat_number("BG123").is_err());
        assert!(validate_vat_number("BG123456781").is_err());
    }

    #[test]
    fn vat_empty_ok() {
        assert!(validate_vat_number("").is_ok());
    }

    #[test]
    fn vat_foreign_loose() {
        assert!(validate_vat_number("DE123456789").is_ok());
        assert!(validate_vat_number("X123456789").is_err());
    }
}
