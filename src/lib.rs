pub mod error;
pub mod format;

use error::UptimeError;
pub use format::Breakdown;

pub fn parse_seconds(input: &str) -> Result<u64, UptimeError> {
    let value = input.trim();
    if value.is_empty() {
        return Err(UptimeError::EmptyInput);
    }
    if !value.chars().all(|ch| ch.is_ascii_digit()) {
        return Err(UptimeError::InvalidNumber { value: value.to_string() });
    }
    value.parse::<u64>().map_err(|_| UptimeError::Overflow { value: value.to_string() })
}

pub fn format_uptime(input: &str) -> Result<String, UptimeError> {
    let total = parse_seconds(input)?;
    Ok(Breakdown::from_seconds(total).compact())
}

pub fn format_csv_row(input: &str) -> Result<String, UptimeError> {
    let total = parse_seconds(input)?;
    Ok(Breakdown::from_seconds(total).to_csv_row())
}

pub fn csv_header() -> &'static str {
    Breakdown::csv_header()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_input() {
        assert_eq!(parse_seconds("   "), Err(UptimeError::EmptyInput));
    }

    #[test]
    fn rejects_non_digits() {
        assert!(matches!(parse_seconds("12x"), Err(UptimeError::InvalidNumber { .. })));
    }

    #[test]
    fn formats_seconds_from_text() {
        assert_eq!(format_uptime("93784").unwrap(), "1d 2h 3m");
    }
}
