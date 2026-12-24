//! ISO calendar dates as whole days since 1970-01-01.

use std::time::{SystemTime, UNIX_EPOCH};

pub fn today_utc() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| (time.as_secs() / 86_400) as i64)
}

pub fn parse(value: &str) -> Result<i64, String> {
    let invalid = || format!("expected an existing date as YYYY-MM-DD, got {value:?}");
    let well_formed = value.len() == 10
        && value.bytes().enumerate().all(|(index, byte)| match index {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if !well_formed {
        return Err(invalid());
    }
    let number = |part: &str| part.parse::<i64>().map_err(|_| invalid());
    let (year, month, day) = (
        number(&value[..4])?,
        number(&value[5..7])?,
        number(&value[8..])?,
    );
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = match month {
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 31,
    };
    if year < 1 || !(1..=12).contains(&month) || !(1..=month_days).contains(&day) {
        return Err(invalid());
    }
    // Counting years from March puts the leap day at the end.
    let (year, month) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let days = 365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + day;
    Ok(days - 719_469)
}

#[cfg(test)]
mod tests {
    use super::{parse, today_utc};

    #[test]
    fn counts_days_across_calendar_boundaries() {
        for (date, days) in [
            ("0001-01-01", -719_162),
            ("1969-12-31", -1),
            ("1970-01-01", 0),
            ("2000-02-29", 11_016),
            ("2000-03-01", 11_017),
            ("2026-12-24", 20_811),
            ("9999-12-31", 2_932_896),
        ] {
            assert_eq!(parse(date), Ok(days), "{date}");
        }
        assert!(today_utc() > 20_000);
    }

    #[test]
    fn rejects_dates_that_do_not_exist() {
        for date in [
            "",
            "0000-01-01",
            "1900-02-29",
            "2023-02-29",
            "2024-00-01",
            "2024-04-31",
            "2024-13-01",
            "2024-2-01",
            "20240201",
            "2024-02-1\u{0661}",
        ] {
            assert!(parse(date).is_err(), "accepted {date:?}");
        }
    }
}
