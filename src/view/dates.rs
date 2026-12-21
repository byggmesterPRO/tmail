//! Centralized date/time display formatting (plan §7: "centralize display
//! formatting"). Rules:
//! - today → `HH:MM`
//! - same year → `Sep 1`
//! - otherwise → `2025`
//!
//! Reader meta line (absolute): `Mon, Sep 1 · 18:32` (mockup `.mm-date`).

use time::OffsetDateTime;
use time::macros::format_description;

pub fn format_clock(now: OffsetDateTime) -> String {
    now.format(format_description!(
        "[weekday repr:short] [month repr:short] [day padding:none] · [hour]:[minute]"
    ))
    .expect("clock format is valid")
}

/// Absolute header date for the reader meta line.
pub fn format_absolute(timestamp: OffsetDateTime) -> String {
    timestamp
        .format(format_description!(
            "[weekday repr:short], [month repr:short] [day padding:none] · [hour]:[minute]"
        ))
        .expect("absolute date format is valid")
}

pub fn format_relative(now: OffsetDateTime, timestamp: OffsetDateTime) -> String {
    if timestamp > now {
        // Clock skew or future-dated mail: show the time of day.
        return format_time(timestamp);
    }
    let today = now.date();
    let day = timestamp.date();
    if day == today {
        format_time(timestamp)
    } else if day.year() == today.year() {
        timestamp
            .format(format_description!("[month repr:short] [day padding:none]"))
            .expect("month-day format is valid")
    } else {
        timestamp
            .format(format_description!("[year]"))
            .expect("year format is valid")
    }
}

fn format_time(timestamp: OffsetDateTime) -> String {
    timestamp
        .format(format_description!("[hour]:[minute]"))
        .expect("time format is valid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::{Date, Month, PrimitiveDateTime, Time};

    fn at(y: i32, m: u8, d: u8, h: u8, min: u8) -> OffsetDateTime {
        let month = Month::try_from(m).expect("valid month");
        let date = Date::from_calendar_date(y, month, d).expect("valid date");
        let time = Time::from_hms(h, min, 0).expect("valid time");
        PrimitiveDateTime::new(date, time).assume_offset(crate::domain::time::TZ_PLUS_3)
    }

    fn now() -> OffsetDateTime {
        at(2026, 9, 2, 10, 47)
    }

    #[test]
    fn clock_format() {
        assert_eq!(format_clock(now()), "Wed Sep 2 · 10:47");
    }

    #[test]
    fn relative_buckets() {
        let n = now();
        assert_eq!(format_relative(n, at(2026, 9, 2, 10, 42)), "10:42");
        assert_eq!(format_relative(n, at(2026, 9, 1, 18, 3)), "Sep 1");
        assert_eq!(format_relative(n, at(2026, 8, 28, 9, 0)), "Aug 28");
        assert_eq!(format_relative(n, at(2025, 12, 30, 9, 0)), "2025");
    }

    #[test]
    fn future_timestamp_is_time_only() {
        let n = now();
        assert_eq!(format_relative(n, at(2026, 9, 2, 23, 0)), "23:00");
    }
}
