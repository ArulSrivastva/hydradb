//! The Cypher date-string parser.
//!
//! Every path that turns text into a date uses this function: the
//! experimental engine's `date(...)` and casts, the DataFusion engine's
//! `date(...)`, and stored date properties through
//! `hydradb_graph_types::DateValue::parse_iso`. One parser means a date that
//! can be written can always be queried with the same string, and the two
//! engines cannot drift apart on what they accept.
//!
//! The crate depends only on chrono so that `hydradb-cypher-engine` can use it
//! without taking on Arrow through `hydradb-graph-types`.

use chrono::NaiveDate;

/// A date string (§21.2 SR59), including reduced year/month precision.
///
/// Accepts `YYYY-MM-DD`, `YYYY-MM` (the first of the month), `YYYY` (the first
/// of January), the basic form `YYYYMMDD`, and an optional leading `+` or `-`
/// sign on the year. Years have at least four digits; months and days have
/// exactly two. The day must exist on the proleptic Gregorian calendar.
pub fn parse_date(text: &str) -> Option<NaiveDate> {
    let (sign, digits) = match text.as_bytes().first()? {
        b'+' => (1, &text[1..]),
        b'-' => (-1, &text[1..]),
        _ => (1, text),
    };
    let parts = digits.split('-').collect::<Vec<_>>();
    let (year, month, day) = match parts.as_slice() {
        [year, month, day] => (*year, *month, *day),
        [year, month] => (*year, *month, "01"),
        [basic] if basic.len() == 8 && basic.bytes().all(|byte| byte.is_ascii_digit()) => (&basic[..4], &basic[4..6], &basic[6..]),
        [year] if year.len() >= 4 => (*year, "01", "01"),
        _ => return None,
    };
    let all_digits = |part: &str, length: usize| part.len() == length && part.bytes().all(|byte| byte.is_ascii_digit());
    if year.len() < 4 || !year.bytes().all(|byte| byte.is_ascii_digit()) || !all_digits(month, 2) || !all_digits(day, 2) {
        return None;
    }
    NaiveDate::from_ymd_opt(sign * year.parse::<i32>().ok()?, month.parse().ok()?, day.parse().ok()?)
}

#[cfg(test)]
mod tests {
    use super::parse_date;
    use chrono::NaiveDate;

    #[test]
    fn parses_standard_and_reduced_precision_dates() {
        assert_eq!(parse_date("2024-03-15"), NaiveDate::from_ymd_opt(2024, 3, 15));
        assert_eq!(parse_date("2024-03"), NaiveDate::from_ymd_opt(2024, 3, 1));
        assert_eq!(parse_date("2024"), NaiveDate::from_ymd_opt(2024, 1, 1));
        assert_eq!(parse_date("20240315"), NaiveDate::from_ymd_opt(2024, 3, 15));
    }

    #[test]
    fn parses_signed_and_extended_years() {
        assert_eq!(parse_date("+2024-01-02"), NaiveDate::from_ymd_opt(2024, 1, 2));
        assert_eq!(parse_date("-0044-03-15"), NaiveDate::from_ymd_opt(-44, 3, 15));
        assert_eq!(parse_date("+10000-01-01"), NaiveDate::from_ymd_opt(10000, 1, 1));
        assert_eq!(parse_date("+10000"), NaiveDate::from_ymd_opt(10000, 1, 1));
        assert_eq!(parse_date("-10000"), NaiveDate::from_ymd_opt(-10000, 1, 1));
    }

    #[test]
    fn rejects_invalid_dates_and_malformed_components() {
        assert_eq!(parse_date(""), None);
        assert_eq!(parse_date("202"), None);
        assert_eq!(parse_date("2024-3-15"), None);
        assert_eq!(parse_date("2024-03-5"), None);
        assert_eq!(parse_date("2023-02-29"), None);
        assert_eq!(parse_date("2024-13-01"), None);
        assert_eq!(parse_date("2024-01-01-01"), None);
        assert_eq!(parse_date("+"), None);
        assert_eq!(parse_date("999999999999"), None);
    }
}
