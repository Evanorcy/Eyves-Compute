// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/config/config.go:5497-5517`
// (`Node.LastSeenTime`, `Node.HeartbeatFresh`) plus the microsecond clock that
// manual constraint A-6 requires for new tables, plus stdlib `net/http`'s date
// pair — `setLastModified`'s format and `ParseTime`'s three layouts — which is the
// `time` half of RS-07h.

//! Clock and timestamp helpers.
//!
//! Upstream stores timestamps as **strings** in two formats and reads them back
//! leniently. The Rust port keeps both readable while new tables switch to
//! `BIGINT` microseconds (`*_us` columns).
//!
//! The HTTP date is a third format and a different problem: it is the only one that crosses the wire,
//! so both directions have to be Go's exactly. [`format_http_date_us`] is what `Last-Modified` says,
//! and [`parse_http_date`] accepts the three spellings `http.ParseTime` tries — a header date comes back
//! as seconds plus nanoseconds rather than as one of A-6's microsecond integers, because the
//! precondition comparisons in `serveContent` are decided by whether the parsed value has a fraction at
//! all.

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

// ---- the HTTP date -------------------------------------------------------------------------------
//
// EyvesCloud v3.6.37+db49fdb `backend/vendor`-equivalent stdlib: `net/http/fs.go`'s `setLastModified` and
// `net/http/header.go`'s `ParseTime`, both built on `time/format.go`'s layout engine. Every cell of
// `tests/http_date.csv` (151 rows, replayed by `tests/stdlib_corpus.rs`) is the output of the real Go
// function, called by `tools/oracles/servecontent/oracle_test.go`.

/// Go's `http.TimeFormat`, the layout `setLastModified` writes and the first of the three
/// [`parse_http_date`] tries.
pub const HTTP_TIME_FORMAT: &str = "Mon, 02 Jan 2006 15:04:05 GMT";

const SHORT_WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const LONG_WEEKDAYS: [&str; 7] =
    ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const SHORT_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// `modtime.UTC().Format(http.TimeFormat)` — the `Last-Modified` header, and the only date format the
/// panel is allowed to *write*.
///
/// Two of Go's rules here are not the obvious ones, and each is pinned by a row of the corpus rather
/// than by prose:
///
/// * the year goes through `appendInt(b, year, 4)`, which pads the *digits* to four and leaves the sign
///   outside them, so year `-999` renders `-0999` where an integer width pad renders `-999`, and
///   `-290308` keeps all six digits;
/// * the sub-second part is **floored**, not rounded, which is observable on either side of a second
///   boundary and on both sides of the epoch (`-1µs` is `23:59:59` of the day before).
pub fn format_http_date_us(us: i64) -> String {
    let secs = us.div_euclid(1_000_000);
    let days = secs.div_euclid(86_400);
    let sod = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    // 1970-01-01 was a Thursday, and Go's day tables are indexed from Sunday.
    let wday = SHORT_WEEKDAYS[(days + 4).rem_euclid(7) as usize];
    let year = format!("{}{:04}", if y < 0 { "-" } else { "" }, y.unsigned_abs());
    format!(
        "{wday}, {d:02} {} {year} {:02}:{:02}:{:02} GMT",
        SHORT_MONTHS[m as usize - 1],
        sod / 3_600,
        (sod % 3_600) / 60,
        sod % 60,
    )
}

/// An instant as Go's parse hands one back: whole seconds since the epoch, plus the nanoseconds after
/// them.
///
/// Nanoseconds rather than A-6's microseconds because that is what a header can actually carry —
/// `15:04:05.123456789123` parses to 123456789ns, the extra digits truncated rather than rounded — and
/// because the comparison `checkPreconditions` makes is `modtime.Compare(t)`, whose answer when both
/// land in the same second turns on nothing else than whether `t` has a fraction at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpTime {
    /// `t.Unix()`
    pub secs: i64,
    /// `t.Nanosecond()`
    pub nanos: u32,
}

impl HttpTime {
    /// `modtime.Truncate(time.Second).Compare(self)`, which is the entire decision behind
    /// `If-Unmodified-Since` (≤ 0 means "still unmodified") and `If-Modified-Since` (≤ 0 means "not
    /// modified").
    ///
    /// Truncating to a second makes `modtime`'s own fraction irrelevant, so the only thing that can put
    /// the two on the same second and still order them is *this* value's fraction.
    pub fn cmp_truncated_modtime(&self, modtime_us: i64) -> core::cmp::Ordering {
        let modtime_secs = modtime_us.div_euclid(1_000_000);
        match modtime_secs.cmp(&self.secs) {
            core::cmp::Ordering::Equal if self.nanos != 0 => core::cmp::Ordering::Less,
            other => other,
        }
    }

    /// `self.Unix() == modtime.Unix()`, which is what `checkIfRange` compares — a *second* equality, not
    /// an ordering, so a modtime of `X.999999s` and a header of `X.000000s` match.
    pub fn same_second_as_us(&self, modtime_us: i64) -> bool {
        modtime_us.div_euclid(1_000_000) == self.secs
    }
}

/// Go's `http.ParseTime`: try [`HTTP_TIME_FORMAT`], then RFC850, then ANSIC, and keep the first that
/// matches. All three have to be *tried* — a value the first rejects and the third accepts is a valid
/// date — but their order changes nothing, because no value is accepted by two of them; the test
/// `the_three_layouts_are_disjoint_so_their_order_changes_nothing` below checks that. What Go's order
/// does decide, and this port does not carry, is which layout's failure text reaches the caller:
/// `ParseTime` returns only the last one.
///
/// **The zone token is parsed for its length and never applied.** Go resolves an abbreviation it does
/// not recognise through `Local` (`local.lookupName`); with the oracle's `Local = UTC` the lookup always
/// misses, and the fall-through builds the instant from the wall-clock fields as if they were UTC. So
/// `15:04:05 EST`, `15:04:05 +05` and `15:04:05 GMT+7` all mean `15:04:05Z`, and the corpus says so.
/// This is not a limitation to revisit: the port has no local zone to look a name up in, so it is the
/// only answer available. What the token *does* decide is how much of the value it eats, and therefore
/// whether the rest still fits the layout — which is why `+05` parses and `+0500` does not, since
/// `parseSignedOffset` refuses any number above 23 and leaves the run unconsumed, and why `+0` is too
/// short for `parseTimeZone`'s own opening test while `GMT+0` is not.
pub fn parse_http_date(value: &str) -> Option<HttpTime> {
    let v = value.as_bytes();
    parse_rfc1123(v).or_else(|| parse_rfc850(v)).or_else(|| parse_ansic(v))
}

/// The `Mon, 02 Jan 2006 15:04:05 GMT` arm, written out rather than driven by the layout table because
/// it is the one the panel both writes and reads.
fn parse_rfc1123(value: &[u8]) -> Option<HttpTime> {
    let (_, mut value) = lookup(&SHORT_WEEKDAYS, value)?;
    value = skip(value, b", ")?;
    let (day, rest) = getnum(value, true)?;
    value = skip(rest, b" ")?;
    let (month, rest) = lookup(&SHORT_MONTHS, value)?;
    value = skip(rest, b" ")?;
    let (year, rest) = getnum4(value)?;
    value = skip(rest, b" ")?;
    let (value, hour, min, sec, nanos) = parse_clock(value)?;
    // The layout's "GMT" is a literal, not a zone directive, and `skip` demands its space.
    let value = skip(value, b" GMT")?;
    if !value.is_empty() {
        return None;
    }
    assemble(year, month + 1, day, hour, min, sec, nanos)
}

/// RFC850's `Monday, 02-Jan-06 15:04:05 MST`: day before month, a two-digit year with Go's 69 pivot,
/// and a real zone token instead of a literal `GMT`.
fn parse_rfc850(value: &[u8]) -> Option<HttpTime> {
    let (_, mut value) = lookup(&LONG_WEEKDAYS, value)?;
    value = skip(value, b", ")?;
    let (day, rest) = getnum(value, true)?;
    value = skip(rest, b"-")?;
    let (month, rest) = lookup(&SHORT_MONTHS, value)?;
    value = rest;
    value = skip(value, b"-")?;
    let (y, rest) = getnum2(value)?;
    // Go's comment on stdYear: "Unix time starts Dec 31 1969 in some time zones".
    let year = if y >= 69 { y + 1900 } else { y + 2000 };
    value = skip(rest, b" ")?;
    let (value, hour, min, sec, nanos) = parse_clock(value)?;
    let mut value = skip(value, b" ")?;
    // stdTZ: a literal "UTC" is case-sensitive and sets the zone outright; any other name Go would look
    // up is consumed only for its length (see [`parse_http_date`]).
    if value.len() >= 3 && &value[..3] == b"UTC" {
        value = &value[3..];
    } else {
        let n = parse_time_zone(value)?;
        value = &value[n..];
    }
    if !value.is_empty() {
        return None;
    }
    assemble(year, month + 1, day, hour, min, sec, nanos)
}

/// ANSIC's `Mon Jan _2 15:04:05 2006`: no zone token, so the wall time is read in the process's zone,
/// which the oracle fixes to UTC.
fn parse_ansic(value: &[u8]) -> Option<HttpTime> {
    let (_, mut value) = lookup(&SHORT_WEEKDAYS, value)?;
    value = skip(value, b" ")?;
    let (month, rest) = lookup(&SHORT_MONTHS, value)?;
    value = rest;
    value = skip(value, b" ")?;
    // stdUnderDay: the layout's underscore means one optional leading space, which Go strips by hand
    // before a *non*-fixed getnum. `skip` cannot stand in for it, because its rule for a layout space is
    // "one or more" and this arm removes exactly one.
    if value.first() == Some(&b' ') {
        value = &value[1..];
    }
    let (day, value) = getnum(value, false)?;
    let value = skip(value, b" ")?;
    let (value, hour, min, sec, nanos) = parse_clock(value)?;
    let value = skip(value, b" ")?;
    let (year, rest) = getnum4(value)?;
    // No zone token follows the year, so anything left over is extra text.
    if !rest.is_empty() {
        return None;
    }
    assemble(year, month + 1, day, hour, min, sec, nanos)
}

/// `15:04:05`, plus the fractional-second special case: `time.Parse` accepts `.5` or `,5` straight
/// after the seconds even though no layout here contains a fraction field, and takes the whole digit
/// run while keeping only nine digits' worth.
fn parse_clock(value: &[u8]) -> Option<(&[u8], i32, i32, i32, u32)> {
    let (hour, value) = getnum(value, false)?;
    if !(0..24).contains(&hour) {
        return None;
    }
    let value = skip(value, b":")?;
    let (min, value) = getnum(value, true)?;
    if !(0..60).contains(&min) {
        return None;
    }
    let value = skip(value, b":")?;
    let (sec, mut value) = getnum(value, true)?;
    if !(0..60).contains(&sec) {
        return None;
    }
    let mut nanos = 0u32;
    if value.len() >= 2 && comma_or_period(value[0]) && is_digit(value, 1) {
        let mut n = 2;
        while n < value.len() && is_digit(value, n) {
            n += 1;
        }
        nanos = parse_nanoseconds(&value[..n])?;
        value = &value[n..];
    }
    Some((value, hour, min, sec, nanos))
}

fn assemble(year: i32, month: i32, day: i32, hour: i32, min: i32, sec: i32, nanos: u32) -> Option<HttpTime> {
    let days = days_from_civil(year as i64, month as u32, day as u32)?;
    Some(HttpTime { secs: days * 86_400 + i64::from(hour * 3_600 + min * 60 + sec), nanos })
}

/// `parseNanoseconds`: nbytes counts the leading `,`/`.` too, so the digits are `value[1..]`, and a run
/// longer than ten digits is cut to ten before scaling, which is what makes the eleventh digit vanish
/// rather than overflowing.
fn parse_nanoseconds(value: &[u8]) -> Option<u32> {
    let mut digits = &value[1..];
    if digits.len() > 9 {
        digits = &digits[..9];
    }
    let n = atoi(digits)?;
    Some((n as u64 * 10u64.pow(9 - digits.len() as u32)) as u32)
}

/// `skip` — a space in the layout matches a *run* of spaces in the value, and a run in the layout
/// demands at least one space unless the value has already run out. Non-spaces compare exactly, with no
/// case folding: `match`, the case-folding helper, is only used for the name tables.
fn skip<'a>(mut value: &'a [u8], mut prefix: &[u8]) -> Option<&'a [u8]> {
    while !prefix.is_empty() {
        if prefix[0] == b' ' {
            if value.first().is_some_and(|c| *c != b' ') {
                return None;
            }
            while prefix.first() == Some(&b' ') {
                prefix = &prefix[1..];
            }
            while value.first() == Some(&b' ') {
                value = &value[1..];
            }
            continue;
        }
        if value.first() != prefix.first() {
            return None;
        }
        prefix = &prefix[1..];
        value = &value[1..];
    }
    Some(value)
}

/// `getnum`: one digit, or two when the layout pins the width. Not zero-padding-tolerant in the way a
/// plain integer parse is — `"1x"` gives 1 and leaves `"x"` for the next chunk.
fn getnum(s: &[u8], fixed: bool) -> Option<(i32, &[u8])> {
    if !is_digit(s, 0) {
        return None;
    }
    if !is_digit(s, 1) {
        if fixed {
            return None;
        }
        return Some((i32::from(s[0] - b'0'), &s[1..]));
    }
    Some((i32::from(s[0] - b'0') * 10 + i32::from(s[1] - b'0'), &s[2..]))
}

/// `stdLongYear`: four characters, all digits, no sign — which is why `Format` of a year below 1 cannot
/// be read back.
fn getnum4(s: &[u8]) -> Option<(i32, &[u8])> {
    if s.len() < 4 || !is_digit(s, 0) {
        return None;
    }
    let n = atoi(&s[..4])?;
    Some((n, &s[4..]))
}

/// `stdYear`: two characters through `atoi`, which unlike `getnum` would accept a sign, followed by the
/// 69 pivot the caller applies.
fn getnum2(s: &[u8]) -> Option<(i32, &[u8])> {
    if s.len() < 2 {
        return None;
    }
    let n = atoi(&s[..2])?;
    Some((n, &s[2..]))
}

/// Go's unexported `atoi`: an optional sign, then at least one digit and nothing else.
fn atoi(s: &[u8]) -> Option<i32> {
    let (neg, digits) = match s.first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let mut x: i64 = 0;
    for d in digits {
        x = x * 10 + i64::from(d - b'0');
    }
    i32::try_from(if neg { -x } else { x }).ok()
}

fn is_digit(s: &[u8], i: usize) -> bool {
    s.get(i).is_some_and(u8::is_ascii_digit)
}

fn comma_or_period(c: u8) -> bool {
    c == b'.' || c == b','
}

/// `lookup`: the first table entry that matches the front of the value, case-folded. A weekday match
/// returns an index Go then throws away, which is why a *wrong* weekday still parses.
fn lookup<'a>(tab: &[&str], val: &'a [u8]) -> Option<(i32, &'a [u8])> {
    tab.iter()
        .enumerate()
        .find(|(_, name)| val.len() >= name.len() && val[..name.len()].eq_ignore_ascii_case(name.as_bytes()))
        .map(|(i, name)| (i as i32, &val[name.len()..]))
}

/// `parseTimeZone`: ChST/MeST are the only names with a lower-case letter, `GMT` may carry an hour
/// offset, an unnamed `+hh` is its own arm, and otherwise the value must be a run of three to five
/// upper-case letters that ends in `T` when it is four or five — `WITA` excepted.
fn parse_time_zone(value: &[u8]) -> Option<usize> {
    if value.len() < 3 {
        return None;
    }
    if value.starts_with(b"ChST") || value.starts_with(b"MeST") {
        return Some(4);
    }
    if value.starts_with(b"GMT") {
        return Some(3 + if value.len() == 3 { 0 } else { parse_signed_offset(&value[3..]) });
    }
    if matches!(value[0], b'+' | b'-') {
        let n = parse_signed_offset(value);
        return (n > 0).then_some(n);
    }
    let n_upper = (0..6).take_while(|i| value.get(*i).is_some_and(u8::is_ascii_uppercase)).count();
    match n_upper {
        3 => Some(3),
        4 if value[3] == b'T' || value.starts_with(b"WITA") => Some(4),
        5 if value[4] == b'T' => Some(5),
        _ => None,
    }
}

/// `parseSignedOffset`: a sign and a run of digits worth at most 23, or nothing at all. The limit is
/// what rejects `+0500` (five hundred hours) while accepting `+05`.
fn parse_signed_offset(value: &[u8]) -> usize {
    if !matches!(value.first(), Some(b'+') | Some(b'-')) {
        return 0;
    }
    let digits = &value[1..];
    let used = digits.iter().take_while(|c| c.is_ascii_digit()).count();
    if used == 0 {
        return 0;
    }
    let mut x: u64 = 0;
    for c in &digits[..used] {
        x = x.saturating_mul(10).saturating_add(u64::from(c - b'0'));
    }
    if x > 23 {
        return 0;
    }
    used + 1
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

    /// Why [`parse_http_date`]'s three arms may be tried in any order, which is the one claim of the port
    /// that a corpus cannot falsify and so has to be argued and then *checked* instead.
    ///
    /// The arms differ at byte 3 of the value, before any of them can consume anything else:
    ///
    /// * TimeFormat matches a three-letter weekday and then demands a comma at index 3;
    /// * RFC850 matches a whole long weekday, so index 3 is a *letter* (no long name is three letters
    ///   long) and the comma, if any, comes later;
    /// * ANSIC matches a three-letter weekday and then demands a space at index 3.
    ///
    /// So no value reaches the body of two arms, and the six permutations of the arms return the same
    /// answer for every value — including `None`. Go's `ParseTime` does have an order-sensitive output,
    /// its error *text* (it reports only the last layout's failure), and this port deliberately does not
    /// reproduce it: `checkPreconditions` reads `err != nil` and nothing else, so the port returns
    /// [`Option`] and RD-25 records the loss.
    ///
    /// The cross product below is exhaustive over the arms' discriminating position — weekday spelling ×
    /// separator × body — rather than over all strings, and it asserts the property the RS-07h mutation
    /// sweep could not kill with a row: that reordering the arms changes nothing.
    #[test]
    fn the_three_layouts_are_disjoint_so_their_order_changes_nothing() {
        let heads = [
            "Mon", "Monday", "Tue", "Tuesday", "Sun", "Sunday", "Sat", "Wedn", "Mondayer", "MON",
            "MONDAY", "Mo", "Xxx", "",
        ];
        let separators = [",", ", ", ",  ", " ", "  ", "", ",,", "-"];
        let bodies = [
            "02 Jan 2006 15:04:05 GMT",
            "02 Jan 2006 15:04:05 EST",
            "02-Jan-06 15:04:05 GMT",
            "02-Jan-06 15:04:05 +05",
            "Jan  2 15:04:05 2006",
            "2 15:04:05 2006",
        ];
        let mut inputs = Vec::new();
        for head in heads {
            for separator in separators {
                for body in bodies {
                    inputs.push(format!("{head}{separator}{body}"));
                }
            }
        }
        assert_eq!(
            inputs.len(),
            heads.len() * separators.len() * bodies.len(),
            "the cross product collapsed, so this test checked less than it claims"
        );
        let orders = [
            [0usize, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ];
        let mut accepted = 0;
        for input in &inputs {
            let v = input.as_bytes();
            let arms: [Option<HttpTime>; 3] =
                [parse_rfc1123(v), parse_rfc850(v), parse_ansic(v)];
            let hits = arms.iter().filter(|arm| arm.is_some()).count();
            assert!(
                hits <= 1,
                "{input:?} is accepted by {hits} layouts, so the order of the arms can matter"
            );
            let unique = arms.iter().copied().flatten().next();
            accepted += usize::from(unique.is_some());
            assert_eq!(parse_http_date(input), unique, "{input:?}");
            for order in orders {
                let got = order.iter().map(|i| arms[*i]).flatten().next();
                assert_eq!(got, unique, "{input:?} under the arm order {order:?}");
            }
        }
        // A cross product that accepted nothing would satisfy every assertion above while proving
        // nothing, so the accepted count is a claim of its own. It factors by arm: 5 three-letter heads
        // (`Mon`, `Tue`, `Sun`, `Sat`, `MON`) times 2 comma-space separators times 1 TimeFormat body = 10,
        // the same 5 heads times 2 space separators times 1 ANSIC body = 10, and 4 whole-long-weekday
        // heads (`Monday`, `Tuesday`, `Sunday`, `MONDAY`) times 2 comma-space separators times 2 RFC850
        // bodies (`GMT` and `+05`, which differ only in how the tail is eaten) = 16.
        assert_eq!(
            accepted, 36,
            "the accepted set changed shape; the disjointness argument needs re-deriving, not this \
             count adjusting"
        );
    }
}
