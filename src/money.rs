//! Presentation only. Prices remain exact integer cents and currency codes in data.
pub fn symbol(code: &str) -> &str {
    match code.trim() {
        "USD" => "$",
        "CAD" => "CA$",
        "AUD" => "A$",
        "NZD" => "NZ$",
        "EUR" => "€",
        "GBP" => "£",
        _ => code.trim(),
    }
}
pub fn format(code: &str, cents: i64) -> String {
    let magnitude = cents.unsigned_abs();
    let sign = if cents < 0 { "-" } else { "" };
    let symbol = symbol(code);
    let space = if symbol == code.trim() { " " } else { "" };
    format!(
        "{sign}{symbol}{space}{}.{:02}",
        magnitude / 100,
        magnitude % 100
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn symbols_preserve_exact_cents_and_unknown_codes() {
        assert_eq!(format("USD", 12345), "$123.45");
        assert_eq!(format("GBP", -1), "-£0.01");
        assert_eq!(format("EUR", 0), "€0.00");
        assert_eq!(format("CAD", 100), "CA$1.00");
        assert_eq!(format("XYZ", 120), "XYZ 1.20");
        assert_eq!(format("USD", i64::MIN), "-$92233720368547758.08");
    }
}
