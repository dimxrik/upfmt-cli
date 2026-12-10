use upfmt::error::UptimeError;
use upfmt::{csv_header, format_csv_row, format_uptime, parse_seconds, Breakdown};

#[test]
fn parses_and_formats_full_example() {
    assert_eq!(parse_seconds("93784").unwrap(), 93_784);
    assert_eq!(format_uptime("93784").unwrap(), "1d 2h 3m");
}

#[test]
fn formats_csv_rows_for_export() {
    assert_eq!(csv_header(), "total_seconds,days,hours,minutes,seconds");
    assert_eq!(format_csv_row("93784").unwrap(), "93784,1,2,3,4");
}

#[test]
fn ignores_surrounding_whitespace() {
    assert_eq!(format_uptime(" 3661 ").unwrap(), "1h 1m");
}

#[test]
fn reports_overflow_separately_from_invalid_text() {
    assert!(matches!(
        parse_seconds("999999999999999999999999999999"),
        Err(UptimeError::Overflow { .. })
    ));
    assert!(matches!(parse_seconds("12x"), Err(UptimeError::InvalidNumber { .. })));
}

#[test]
fn csv_format_rejects_overflow() {
    assert!(matches!(
        format_csv_row("999999999999999999999999999999"),
        Err(UptimeError::Overflow { .. })
    ));
}

#[test]
fn exposes_breakdown_for_library_users() {
    let value = Breakdown::from_seconds(90_061);
    assert_eq!(value.days, 1);
    assert_eq!(value.minutes, 1);
    assert_eq!(value.seconds, 1);
}
