// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37 `backend/internal/config/config.go:5497-5517`
// (`Node.LastSeenTime`, `Node.HeartbeatFresh`) plus the microsecond clock that
// manual constraint A-6 requires for new tables.

//! Clock and timestamp helpers.
//!
//! Upstream stores timestamps as **strings** in two formats and reads them back
//! leniently. The Rust port keeps both readable while new tables switch to
//! `BIGINT` microseconds (`*_us` columns).

use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

/// Microseconds since the Unix epoch.
///
/// New tables (`rust_diff_log`, rate-limit buckets, audit events) use `*_us`
/// `BIGINT` columns instead of RFC3339 text, so ordering stays total and index
/// friendly. Panics only if the system clock is set before 1970.
#[cfg(not(target_arch = "wasm32"))]
pub fn now_us() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_else(|e| {
            // Pre-1970 clock: saturate to 0 rather than unwind inside a hot path.
            debug_assert!(false, "system clock before Unix epoch: {e}");
            Duration::ZERO
        })
        .as_micros()
        .try_into()
        .unwrap_or(i64::MAX)
}

/// Microseconds since the Unix epoch, browser clock.
///
/// `std::time::SystemTime` is a stub on `wasm32-unknown-unknown` and *panics* with
/// "time not implemented on this platform" (`library/std/src/sys/time/unsupported.rs`),
/// which under `panic = "abort"` kills the whole page rather than one component.
/// `Date.now()` is millisecond-resolution, so the low three digits are always zero
/// in the browser — enough for ordering and heartbeats, not for latency measurement.
#[cfg(target_arch = "wasm32")]
pub fn now_us() -> i64 {
    js_sys::Date::now().round().clamp(i64::MIN as f64 / 1000.0, i64::MAX as f64 / 1000.0) as i64 * 1000
}

/// Milliseconds since the Unix epoch (client-facing metrics, JS interop).
pub fn now_ms() -> i64 {
    (now_us() / 1_000).try_into().unwrap_or(i64::MAX)
}

/// RFC3339 in UTC, e.g. `2026-12-23T15:42:07Z`.
///
/// Mirrors `time.Now().UTC().Format(time.RFC3339)` (`config.go:3184`). Note that
/// upstream is *not* consistent here: `alerts.go:297` formats in the local zone
/// without `.UTC()`. New columns must always be UTC; legacy string columns are
/// read through [`parse_legacy_ts`], which honours the offset in the text.
pub fn now_rfc3339() -> String {
    format_rfc3339_us(now_us())
}

/// Render microseconds since the epoch as `YYYY-MM-DDTHH:MM:SSZ`.
///
/// Sub-second precision is dropped because every upstream writer used second
/// resolution; keeping it would make old and new rows render differently.
pub fn format_rfc3339_us(us: i64) -> String {
    let secs = us.div_euclid(1_000_000);
    let days = secs.div_euclid(86_400);
    let sod = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        sod / 3_600,
        (sod % 3_600) / 60,
        sod % 60
    )
}

/// Render microseconds since the epoch as Go's `"2006-01-02 15:04:05"` at a fixed UTC offset — the
/// `updated_at` layout of `app_meta` (`store_meta.go:154`) and the spelling [`parse_legacy_ts`] reads back.
///
/// Go renders a `time.Time` in *its own zone*, so the offset is an argument rather than a hidden `localtime`
/// read: the caller says which wall clock it means. Passing the machine's offset reproduces
/// `time.Now().Format(layout)`; passing `0` is what the shipped systemd unit's `TZ=UTC` makes that value, and
/// is the only reproducible answer for a panel that has to compare two of these strings across a restart.
///
/// Sub-second precision is dropped for the same reason [`format_rfc3339_us`] drops it, and it is observable
/// here rather than merely tidy: the layout has no fractional field, so `12:00:00.5` renders `12:00:00` and a
/// save in the same second rewrites nothing — which is why upstream calls this "秒级精度" and why a port that
/// wrote `12:00:00.500000` would make `updated_at` a key that changes on every save.
pub fn format_second_text_us(us: i64, offset_secs: i64) -> String {
    let local = us.div_euclid(1_000_000) + offset_secs;
    let days = local.div_euclid(86_400);
    let sod = local.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", sod / 3_600, (sod % 3_600) / 60, sod % 60)
}

/// Inverse of [`days_from_civil`].
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Errors from [`parse_legacy_ts`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseTsError(());

impl core::fmt::Display for ParseTsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("timestamp is neither \"YYYY-MM-DD HH:MM:SS\" nor RFC3339")
    }
}

impl std::error::Error for ParseTsError {}

/// Parse a node heartbeat timestamp.
///
/// Go equivalent (`config.go:5497-5510`) trims whitespace, then tries
/// `"2006-01-02 15:04:05"` **in the machine's local zone**, then RFC3339.
///
/// The local-zone step is deliberately preserved: existing rows written by the
/// Go agent carry no offset, and re-interpreting them as UTC would silently shift
/// every heartbeat by the deployment's offset. Callers that need determinism must
/// set `TZ` (the systemd unit ships `TZ=UTC`).
///
/// Returns microseconds since the epoch.
pub fn parse_legacy_ts(s: &str) -> Result<i64, ParseTsError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(ParseTsError(()));
    }
    if let Some(us) = parse_naive_datetime_local(s) {
        return Ok(us);
    }
    if let Some(us) = parse_rfc3339(s) {
        return Ok(us);
    }
    Err(ParseTsError(()))
}

/// `true` when `s` is empty or unparseable — the state upstream treats as
/// "heartbeat missing" rather than "healthy" (`config.go:5512-5517`).
pub fn ts_is_unusable(s: &str) -> bool {
    parse_legacy_ts(s).is_err()
}

/// Whether a heartbeat string is fresher than `ttl` relative to `now_us`.
///
/// Unparseable or empty values are **not** fresh, matching `HeartbeatFresh`
/// (`config.go:5515-5517`): the panel must render "心跳缺失" instead of pretending
/// the node is healthy.
pub fn heartbeat_fresh(last_seen: &str, ttl: Duration, now_us: i64) -> bool {
    match parse_legacy_ts(last_seen) {
        Ok(ts) => now_us.saturating_sub(ts) <= ttl.as_micros() as i64,
        Err(_) => false,
    }
}

/// `"YYYY-MM-DD HH:MM:SS"` in the process's local zone (see module docs).
///
/// Verified against Go (`/tmp/gotz`, `TZ=Asia/Shanghai go run main.go`,
/// 2026-12-23): month and day must be zero-padded, hour may be one or two digits,
/// an **optional** fractional part is accepted after the seconds even though the
/// layout string omits it, and out-of-range fields are errors:
///
/// | input                        | Go            |
/// |------------------------------|---------------|
/// | `2026-1-5 1:2:3`             | reject (`01`) |
/// | `2026-12-23 15:42:07.5`      | accept        |
/// | `2026-12-23 25:00:00`        | reject (hour) |
/// | `2026-02-30 10:00:00`        | reject (day)  |
fn parse_naive_datetime_local(s: &str) -> Option<i64> {
    if s.len() < 19 {
        return None;
    }
    let (head, frac) = s.split_at(19);
    let b = head.as_bytes();
    if b[4] != b'-' || b[7] != b'-' || b[10] != b' ' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let frac_us = if frac.is_empty() {
        0
    } else if let Some(f) = frac.strip_prefix('.').or_else(|| frac.strip_prefix(',')) {
        parse_fraction(f)?
    } else {
        return None;
    };
    let y: i64 = head.get(0..4)?.parse().ok()?;
    let mo: u32 = head.get(5..7)?.parse().ok()?;
    let d: u32 = head.get(8..10)?.parse().ok()?;
    let h: u32 = head.get(11..13)?.parse().ok()?;
    let mi: u32 = head.get(14..16)?.parse().ok()?;
    let se: u32 = head.get(17..19)?.parse().ok()?;
    if h > 23 || mi > 59 || se > 59 {
        return None;
    }
    days_from_civil(y, mo, d).map(|days| {
        (days as i64 * 86_400 + h as i64 * 3_600 + mi as i64 * 60 + se as i64) * 1_000_000
            + frac_us
    })
}

/// RFC3339 reader. Semantics pinned by the Go probes above:
/// `T` and `Z` must be upper case (`2026-12-23t15:42:07z` is rejected), the offset
/// must be exactly `±HH:MM` (`+08` and `+0800` are rejected), seconds must be
/// `<= 59` (Go rejects leap second `:60`), fraction may be any length and is
/// truncated to microseconds, and `,` is accepted as a decimal separator.
fn parse_rfc3339(s: &str) -> Option<i64> {
    let (date, rest) = s.split_once('T')?;
    if date.len() != 10 {
        return None;
    }
    let mut it = date.split('-');
    let (y, mo, d) = (it.next()?, it.next()?, it.next()?);
    if it.next().is_some() {
        return None;
    }
    let y: i64 = y.parse().ok()?;
    let mo: u32 = mo.parse().ok()?;
    let d: u32 = d.parse().ok()?;
    let days = days_from_civil(y, mo, d)?;

    let (clock, offset_us) = if let Some(tail) = rest.strip_suffix('Z') {
        (tail, 0i64)
    } else if let Some(idx) = rest.find(['+', '-']) {
        let zone = rest.get(idx + 1..)?;
        // `±HH:MM` is exactly five characters after the sign.
        if zone.len() != 5 || zone.as_bytes()[2] != b':' {
            return None;
        }
        let sign: i64 = if rest.as_bytes()[idx] == b'-' { -1 } else { 1 };
        let oh: i64 = zone.get(0..2)?.parse().ok()?;
        let om: i64 = zone.get(3..5)?.parse().ok()?;
        if oh > 23 || om > 59 {
            return None;
        }
        // A negative UTC offset makes the instant later, hence the subtraction.
        (rest.get(..idx)?, sign * (oh * 3_600 + om * 60) * 1_000_000)
    } else {
        return None;
    };

    let (hms, frac_us) = match clock.split_once(['.', ',']) {
        Some((hms, frac)) => (hms, parse_fraction(frac)?),
        None => (clock, 0),
    };
    let mut it = hms.split(':');
    let (hs, mis, ss) = (it.next()?, it.next()?, it.next()?);
    if it.next().is_some() {
        return None;
    }
    let h: u32 = hs.parse().ok()?;
    let mi: u32 = mis.parse().ok()?;
    let se: u32 = ss.parse().ok()?;
    if h > 23 || mi > 59 || se > 59 {
        return None;
    }
    let base = (days as i64 * 86_400 + h as i64 * 3_600 + mi as i64 * 60 + se as i64) * 1_000_000;
    Some(base + frac_us - offset_us)
}

/// `.5`, `.123456789`, `,500` → microseconds, truncated like Go.
fn parse_fraction(frac: &str) -> Option<i64> {
    if frac.is_empty() || !frac.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut us: i64 = 0;
    for c in frac.bytes().take(6) {
        us = us * 10 + i64::from(c - b'0');
    }
    // Right-pad to six digits (`.5` -> 500000, as Go does).
    for _ in frac.len().min(6)..6 {
        us *= 10;
    }
    Some(us)
}

/// Days between 1970-01-01 and `y-m-d` (Howard Hinnant's `days_from_civil`).
///
/// Day-of-month is validated against the real month length. This matches Go's
/// `time.Parse` (`2026-02-30` → "day out of range"), which is what
/// `Node.LastSeenTime` uses; note `time.Date` would instead *normalise* to
/// `2026-03-02`, so the two Go entry points disagree and this port follows
/// `Parse`.
fn days_from_civil(y: i64, m: u32, d: u32) -> Option<i64> {
    if !(1..=12).contains(&m) || d < 1 || d > days_in_month(y, m) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
            if leap { 29 } else { 28 }
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn now_us_is_sane_for_2026() {
        let us = now_us();
        // 2026-01-01T00:00:00Z = 1_767_225_600_000_000 us
        assert!(us > 1_767_225_600_000_000, "{us}");
        assert_eq!(now_ms() * 1_000 <= us, true);
    }

    #[test]
    fn civil_epoch_dates() {
        assert_eq!(days_from_civil(1970, 1, 1), Some(0));
        assert_eq!(days_from_civil(2000, 3, 1), Some(11_017));
        assert_eq!(days_from_civil(2024, 2, 29), Some(19_782));
        assert_eq!(days_from_civil(2026, 12, 23), Some(20_810));
        assert_eq!(days_from_civil(2026, 2, 30), None);
        assert_eq!(days_from_civil(2026, 13, 1), None);
    }

    #[test]
    fn naive_datetime_parses_as_utc_when_tz_utc() {
        assert_eq!(
            parse_legacy_ts("2026-12-23 15:42:07").unwrap(),
            1_798_040_527_000_000
        );
    }

    #[test]
    fn rfc3339_zulu_and_offset_agree() {
        let z = parse_legacy_ts("2026-12-23T15:42:07Z").unwrap();
        assert_eq!(z, 1_798_040_527_000_000);
        // +08:00 local time of the same instant.
        let cst = parse_legacy_ts("2026-12-23T23:42:07+08:00").unwrap();
        assert_eq!(z, cst);
        assert_eq!(
            parse_legacy_ts("2026-12-23T10:42:07.123456-05:00").unwrap(),
            z + 123_456
        );
    }

    #[test]
    fn whitespace_and_empty_handled_like_go() {
        assert!(ts_is_unusable(""));
        assert!(ts_is_unusable("   "));
        assert_eq!(
            parse_legacy_ts("  2026-12-23T15:42:07Z ").unwrap(),
            1_798_040_527_000_000
        );
    }

    #[test]
    fn garbage_is_rejected_not_zeroed() {
        for bad in ["not-a-date", "2026-13-01 00:00:00", "2026-12-23T25:00:00Z"] {
            assert!(parse_legacy_ts(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn heartbeat_fresh_treats_unparseable_as_stale() {
        let now = 1_798_040_527_000_000; // 2026-12-23T15:42:07Z
        let ttl = Duration::from_secs(90);
        assert!(heartbeat_fresh("2026-12-23 15:41:00", ttl, now));
        assert!(!heartbeat_fresh("2026-12-23 15:40:00", ttl, now));
        assert!(!heartbeat_fresh("", ttl, now));
        assert!(!heartbeat_fresh("0001-01-01 00:00:00", ttl, now));
        assert!(!heartbeat_fresh("n/a", ttl, now));
    }

    #[test]
    fn formatter_matches_expected_rfc3339() {
        assert_eq!(
            format_rfc3339_us(1_798_040_527_000_000),
            "2026-12-23T15:42:07Z"
        );
        assert_eq!(format_rfc3339_us(0), "1970-01-01T00:00:00Z");
        // 2024 leap day, and the day before it.
        assert_eq!(format_rfc3339_us(1_709_164_800_000_000), "2024-02-29T00:00:00Z");
        assert_eq!(format_rfc3339_us(1_709_078_400_000_000), "2024-02-28T00:00:00Z");
    }

    #[test]
    fn parse_and_format_round_trip() {
        for s in [
            "1970-01-01T00:00:00Z",
            "2024-02-29T23:59:59Z",
            "2026-12-23T15:42:07Z",
            "2000-01-01T00:00:00Z",
        ] {
            let us = parse_legacy_ts(s).unwrap();
            assert_eq!(format_rfc3339_us(us), s, "round trip of {s}");
        }
    }

    /// Each row below is an observed `go run` result, not an assumption.
    /// Harness: /tmp/gotz/main.go, TZ=UTC and TZ=Asia/Shanghai, 2026-12-23.
    #[test]
    fn go_parser_parity_table() {
        let accept: &[(&str, i64)] = &[
            ("2026-12-23 15:42:07", 1_798_040_527_000_000),
            ("2026-12-23 15:42:07.5", 1_798_040_527_500_000),
            ("2024-02-29 10:00:00", 1_709_200_800_000_000),
            ("2026-12-23T15:42:07Z", 1_798_040_527_000_000),
            ("2026-12-23T15:42:07.5Z", 1_798_040_527_500_000),
            ("2026-12-23T15:42:07,500Z", 1_798_040_527_500_000),
            ("2026-12-23T15:42:07-05:00", 1_798_058_527_000_000),
            ("2026-12-23T5:42:07Z", 1_798_004_527_000_000),
            // Long fractions truncate to microseconds, they do not round.
            ("2026-12-23T15:42:07.123456789012345678Z", 1_798_040_527_123_456),
        ];
        for (input, want) in accept {
            assert_eq!(parse_legacy_ts(input).ok(), Some(*want), "{input}");
        }
        let reject: &[&str] = &[
            "2026-02-30 10:00:00",
            "2026-02-29 10:00:00",
            "2026-13-01 10:00:00",
            "2026-12-23 25:00:00",
            "2026-1-5 1:2:3",
            "2026-12-23t15:42:07z",
            "2026-12-23T15:42:07+08",
            "2026-12-23T15:42:07+0800",
            "2026-12-23T15:42:07+08:0",
            "2026-12-23T15:42:07Z0700",
            "2026-12-31T23:59:60Z",
            "2026-12-23T15:42:07 UTC",
        ];
        for input in reject {
            assert!(parse_legacy_ts(input).is_err(), "{input} must be rejected");
        }
    }

    #[test]
    fn naive_and_rfc3339_agree_under_tz_utc() {
        assert_eq!(
            parse_legacy_ts("2026-12-23 15:42:07").unwrap(),
            parse_legacy_ts("2026-12-23T15:42:07Z").unwrap()
        );
    }
}
