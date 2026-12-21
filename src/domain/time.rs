//! Shared timestamp construction (ticket 7ayf): one writer per offset and
//! per fixture epoch, so the "this offset is valid" expects and the mock
//! clock base cannot drift apart between the backend mapper, the domain,
//! and the test fixtures.
//!
//! The app carries `OffsetDateTime` end to end (backend date mapping,
//! epoch fallbacks, fixtures), so UTC is represented as the offset-zero
//! `UtcOffset` in the same type every other timestamp uses — one type,
//! one offset-preserving pipeline.

use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};

/// The UTC fixed offset (offset-zero [`UtcOffset`]).
pub const UTC: UtcOffset = UtcOffset::UTC;

/// The mock-fixture zone (+03:00): `app::mock` timestamps are authored
/// against it and the date-format tests assert in it, so fixture times and
/// rendering expectations can never disagree.
pub const TZ_PLUS_3: UtcOffset = match UtcOffset::from_hms(3, 0, 0) {
    Ok(tz) => tz,
    Err(_) => unreachable!(),
};

/// Unix seconds of the shared fixture "now" (`2026-09-02 10:47:00 +03:00`,
/// see `app::mock::now`); the draft tests offset from the same base.
pub const MOCK_NOW_SECS: i64 = 1_788_335_220;

/// Unix `secs` as a UTC-anchored timestamp (`None` when out of range).
pub fn from_unix(secs: i64) -> Option<OffsetDateTime> {
    OffsetDateTime::from_unix_timestamp(secs)
        .ok()
        .map(|dt| dt.to_offset(UTC))
}

/// The current wall clock in the system's local offset, falling back to
/// UTC when the platform cannot determine the local offset.
pub fn now_local() -> OffsetDateTime {
    OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc())
}

/// Parse an RFC 3339 timestamp, preserving its source offset (`None` when
/// malformed or out of range).
pub fn parse_rfc3339(value: &str) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(value, &Rfc3339).ok()
}

/// Format a timestamp as RFC 3339 (UTC offsets render as `Z`).
pub fn format_rfc3339(timestamp: OffsetDateTime) -> String {
    timestamp
        .format(&Rfc3339)
        .expect("RFC 3339 formatting of an OffsetDateTime cannot fail")
}

/// The Unix epoch as a UTC-anchored timestamp: the stable fallback for a
/// missing or unparseable Date header (ADR 0001 finding 2) — it renders as
/// an explicit unknown date, never as "now".
pub fn epoch() -> OffsetDateTime {
    from_unix(0).expect("epoch is valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The offsets are compile-time-validated consts, so the unreachable
    /// branches can never fire; the values are pinned so a typo in one
    /// cannot silently shift every fixture.
    #[test]
    fn offsets_and_epoch_are_pinned() {
        assert_eq!(UTC.whole_seconds(), 0);
        assert_eq!(TZ_PLUS_3.whole_seconds(), 3 * 3600);
        assert_eq!(format_rfc3339(epoch()), "1970-01-01T00:00:00Z");
        assert_eq!(
            format_rfc3339(from_unix(MOCK_NOW_SECS).expect("fixture epoch")),
            "2026-09-02T07:47:00Z"
        );
    }

    /// Out-of-range Unix seconds stay `None` instead of panicking.
    #[test]
    fn from_unix_rejects_out_of_range() {
        assert!(from_unix(i64::MAX).is_none());
        assert!(from_unix(i64::MIN).is_none());
    }
}
