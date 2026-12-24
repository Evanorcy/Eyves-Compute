// SPDX-License-Identifier: Apache-2.0
//
// Ports Go 1.26.11 `net/netip` (and the two `net` helpers built on it) for the EyvesCloud Rust port.
// See NOTICE for provenance and licensing.

//! `net/netip`: the address grammar the panel's *security* decisions are written in.
//!
//! **Why this module is separate from [`crate::gourl`].** `gourl` answered the RS-03 question — is
//! this Origin header the same origin — and needed only `ParseAddr`'s verdict. RS-04's config edge
//! asks the opposite kind of question: `internal/config/panel_access.go` decides whether a client IP
//! falls inside a CIDR range (`ipInRanges`, `normalizeIPRange`) and `ssl_paths.go` decides whether a
//! configured certificate directory is usable. Those need `ParsePrefix`, `Prefix.Masked`,
//! `Prefix.Contains`, `Addr.Unmap`, `Addr.Is4In6` and `Addr.String` — a second half of the same
//! standard library, with its own frozen error texts.
//!
//! **Why a port and not `std::net`.** Three divergences are load-bearing:
//!
//! * `Ipv4Addr`/`Ipv6Addr` accept what netip refuses: `010.0.0.1` (leading zero) parses in Rust and
//!   is `IPv4 field has octet with leading zero` in netip, so a `010.0.0.0/8` allowlist entry would
//!   silently become "10.0.0.0/8" — a range nobody configured.
//! * Rust has no CIDR type at all; `IpAddr` plus a mask byte is not the same thing as `netip.Prefix`,
//!   whose `Contains` refuses across families and whose `Masked` is what `normalizeIPRange` compares.
//! * `Ipv6Addr::to_string()` keeps the `::ffff:` prefix that Go's `net.IP.String` drops, while
//!   netip's `Addr.String` *keeps* it and still prints the tail as a dotted quad. Two families of
//!   printing, one type of bytes; only netip's rules answer the questions asked here.
//!
//! Every row of `tests/netip_prefix.csv` — recorded from the real `net/netip` by
//! `refbackend/internal/rs04oracle` — is replayed against this module.
//!
//! # Facts the corpus pinned
//!
//! * `ParsePrefix` splits at the **last** `/`, so `1.2.3.4/8/8` fails in `ParseAddr("1.2.3.4/8")`
//!   with `unexpected character (at "/8")`, not in the bits.
//! * the bits must be canonical: `/08` is `bad bits after slash: "08"` even though `Atoi` reads it as
//!   8, and `/ 8` is refused by the same sentence.
//! * a zone cannot survive the parse: `IPv6 zones cannot be present in a prefix`, checked before the
//!   bits, so `fe80::1%eth0/64` reports the zone and not a bad length.
//! * `Contains` is family-blind-by-design: `0.0.0.0/0` does not contain `::`, and `::/0` does not
//!   contain `10.0.0.7` — but `::/0` *does* contain `::ffff:10.0.0.7`, which is why `Unmap` exists.
//! * `Addr.String` on a v4-mapped address is `::ffff:1.2.3.4` — the prefix is kept, the tail is a
//!   dotted quad — so `::ffff:0:0/96` masks to `::ffff:0.0.0.0/96`.

use crate::gourl::go_quote;
use std::net::{Ipv4Addr, Ipv6Addr};

/// What `netip.ParseAddr` produced: the 16 bytes, the family flag, and the zone text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Addr {
    /// `Addr.As16`. A plain dotted quad is stored in its v4-mapped form, which is what netip does
    /// internally too (`AddrFrom4` widens before masking).
    pub bytes: [u8; 16],
    /// True for a plain dotted quad. A v4-mapped address is *not* `is4` — netip only sets that
    /// flag through `AddrFrom4`, which is what the `. `-first branch of `ParseAddr` calls.
    pub is4: bool,
    /// `Addr.Zone`: empty for every address without a scope, including `::`.
    pub zone: String,
}

/// `netip.parseAddrError`.
///
/// netip's message reaches the panel in one place — `parse_host`'s `invalid host: %w` — and the
/// `at` field is a *suffix of the working string*, not of the input, which is why the two are kept
/// apart the way Go keeps them apart.
pub struct NetipError {
    msg: &'static str,
    at: Option<String>,
}

impl NetipError {
    /// `func (err parseAddrError) Error()`. `in_` is the whole `ParseAddr` input.
    pub fn display(&self, in_: &str) -> String {
        match &self.at {
            Some(at) => format!("ParseAddr({}): {} (at {})", go_quote(in_), self.msg, go_quote(at)),
            None => format!("ParseAddr({}): {}", go_quote(in_), self.msg),
        }
    }
}

fn netip_err(msg: &'static str, at: Option<&str>) -> NetipError {
    NetipError { msg, at: at.map(str::to_owned) }
}

/// `netip.ParseAddr`: the first of `.`, `:`, `%` picks the grammar.
pub fn parse_addr(s: &str) -> Result<Addr, NetipError> {
    match s.bytes().position(|c| matches!(c, b'.' | b':' | b'%')) {
        Some(i) => match s.as_bytes()[i] {
            b'.' => parse_ipv4(s),
            b':' => parse_ipv6(s),
            // "Assume that this was trying to be an IPv6 address with a zone specifier, but the
            // address is missing."
            _ => Err(netip_err("missing IPv6 address", None)),
        },
        None => Err(netip_err("unable to parse IP", None)),
    }
}

/// `netip.parseIPv4`.
fn parse_ipv4(in_: &str) -> Result<Addr, NetipError> {
    let mut fields = [0u8; 4];
    parse_ipv4_fields(in_, 0, in_.len(), &mut fields)?;
    Ok(Addr { bytes: mapped(&fields), is4: true, zone: String::new() })
}

/// `netip.parseIPv4Fields(in, off, end, fields)`: four decimal octets, no leading zeros, no value
/// above 255, and no trailing or empty field. `fields` receives exactly the four octets, as in Go's
/// 4-element slice. `off..end` is what gets parsed while errors quote all of `in_`, which is the
/// shape the embedded-IPv4 branch of `parseIPv6` needs.
fn parse_ipv4_fields(in_: &str, off: usize, end: usize, fields: &mut [u8]) -> Result<(), NetipError> {
    let s = &in_[off..end];
    let b = s.as_bytes();
    let mut val = 0u32;
    let mut pos = 0usize;
    let mut dig_len = 0usize;
    for i in 0..b.len() {
        if b[i].is_ascii_digit() {
            if dig_len == 1 && val == 0 {
                return Err(netip_err("IPv4 field has octet with leading zero", None));
            }
            val = val * 10 + u32::from(b[i] - b'0');
            dig_len += 1;
            if val > 255 {
                return Err(netip_err("IPv4 field has value >255", None));
            }
        } else if b[i] == b'.' {
            // ".1.2.3", "1.2.3." and "1..2.3" all land here.
            if i == 0 || i == b.len() - 1 || b[i - 1] == b'.' {
                return Err(netip_err("IPv4 field must have at least one digit", Some(&s[i..])));
            }
            // "1.2.3.4.5"
            if pos == 3 {
                return Err(netip_err("IPv4 address too long", None));
            }
            fields[pos] = val as u8;
            pos += 1;
            val = 0;
            dig_len = 0;
        } else {
            return Err(netip_err("unexpected character", Some(&s[i..])));
        }
    }
    if pos < 3 {
        return Err(netip_err("IPv4 address too short", None)); // this is what kills `127.1`
    }
    fields[3] = val as u8;
    Ok(())
}

/// `netip.parseIPv6`, including the trailing embedded IPv4 form and a `%zone`.
fn parse_ipv6(in_: &str) -> Result<Addr, NetipError> {
    // The zone is split off up front; a `%` with nothing behind it is an error, and Go imposes
    // no character rules on the zone itself.
    let (mut s, zone) = match in_.find('%') {
        Some(i) => {
            let zone = &in_[i + 1..];
            if zone.is_empty() {
                return Err(netip_err("zone must be a non-empty string", None));
            }
            (&in_[..i], zone)
        }
        None => (in_, ""),
    };
    let has_zone = !zone.is_empty();
    let mut ip = [0u8; 16];
    let mut ellipsis: i32 = -1;
    if s.as_bytes().first() == Some(&b':') && s.as_bytes().get(1) == Some(&b':') {
        ellipsis = 0;
        s = &s[2..];
        if s.is_empty() {
            return Ok(Addr { bytes: ip, is4: false, zone: zone.to_string() });
        }
    }
    let mut i = 0usize;
    while i < 16 {
        let mut off = 0usize;
        let mut acc = 0u32;
        let b = s.as_bytes();
        while off < b.len() {
            let digit = match b[off] {
                c @ b'0'..=b'9' => u32::from(c - b'0'),
                c @ b'a'..=b'f' => u32::from(c - b'a') + 10,
                c @ b'A'..=b'F' => u32::from(c - b'A') + 10,
                _ => break,
            };
            acc = (acc << 4) + digit;
            // More than four hex digits, or a value that overflowed a uint16, is a hard error.
            if off > 3 {
                return Err(netip_err("each group must have 4 or less digits", Some(s)));
            }
            if acc > u32::from(u16::MAX) {
                return Err(netip_err("IPv6 field has value >=2^16", Some(s)));
            }
            off += 1;
        }
        if off == 0 {
            return Err(netip_err("each colon-separated field must have at least one digit", Some(s)));
        }
        if off < b.len() && b[off] == b'.' {
            // Trailing embedded IPv4: Go reparses the tail out of the *original* string, with the
            // zone cut off, so the octets are located by offset rather than by slice.
            if ellipsis < 0 && i != 12 {
                return Err(netip_err(
                    "embedded IPv4 address must replace the final 2 fields of the address",
                    Some(s),
                ));
            }
            if i + 4 > 16 {
                return Err(netip_err(
                    "too many hex fields to fit an embedded IPv4 at the end of the address",
                    Some(s),
                ));
            }
            let mut end = in_.len();
            if has_zone {
                end -= zone.len() + 1;
            }
            parse_ipv4_fields(in_, end - s.len(), end, &mut ip[i..i + 4])?;
            s = "";
            i += 4;
            break;
        }
        ip[i] = (acc >> 8) as u8;
        ip[i + 1] = acc as u8;
        i += 2;
        s = &s[off..];
        if s.is_empty() {
            break;
        }
        if !s.starts_with(':') {
            return Err(netip_err("unexpected character, want colon", Some(s)));
        }
        if s.len() == 1 {
            return Err(netip_err("colon must be followed by more characters", Some(s)));
        }
        s = &s[1..];
        if s.starts_with(':') {
            if ellipsis >= 0 {
                return Err(netip_err("multiple :: in address", Some(s)));
            }
            ellipsis = i as i32;
            s = &s[1..];
            if s.is_empty() {
                break;
            }
        }
    }
    if !s.is_empty() {
        return Err(netip_err("trailing garbage after address", Some(s)));
    }
    if i < 16 {
        if ellipsis < 0 {
            return Err(netip_err("address string too short", None));
        }
        // Expand `::`: shift everything from the ellipsis right, then zero the gap.
        let n = 16 - i;
        let e = ellipsis as usize;
        let mut j = i;
        while j > e {
            j -= 1;
            ip[j + n] = ip[j];
        }
        ip[e..e + n].fill(0);
    } else if ellipsis >= 0 {
        return Err(netip_err("the :: must expand to at least one field of zeros", None));
    }
    Ok(Addr { bytes: ip, is4: false, zone: zone.to_string() })
}

/// `net.ParseIP`, which since Go 1.17 is `netip.ParseAddr` plus a zone rejection, widened through
/// `Addr::As16` (so an IPv4 becomes the v4-mapped `::ffff:a.b.c.d`).
///
/// Going through [`parse_addr`] instead of Rust's `Ipv4Addr`/`Ipv6Addr` keeps one grammar in
/// this crate — the grammar that `parse_host` above also has to apply. Rust's parsers differ in
/// ways that would matter here: `Ipv6Addr` accepts no zone at all (Go parses `::1%eth0` and only
/// `net.ParseIP` rejects it), and Rust's IPv4 grammar has never been identical to netip's on
/// leading zeros and short forms.
pub fn parse_ip(s: &str) -> Option<[u8; 16]> {
    if s.is_empty() {
        return None;
    }
    let addr = parse_addr(s).ok()?;
    if !addr.zone.is_empty() {
        return None;
    }
    Some(addr.bytes)
}

fn mapped(octets: &[u8; 4]) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[10] = 0xff;
    b[11] = 0xff;
    b[12..].copy_from_slice(octets);
    b
}

/// `net.IP.String()`. A v4-in-v6 address prints as a dotted quad (Go reaches that through
/// `To4()`, which only recognises the `ffff` prefix, so `::102:304` stays in hex), everything
/// else uses the RFC 5952 form that `netip` and Rust's `Ipv6Addr` agree on.
pub fn ip_string(b: &[u8; 16]) -> String {
    if is_v4_in_v6(b) {
        return Ipv4Addr::new(b[12], b[13], b[14], b[15]).to_string();
    }
    Ipv6Addr::from(*b).to_string()
}

/// True for the `::ffff:a.b.c.d` shape (and only that shape).
pub fn is_v4_in_v6(b: &[u8; 16]) -> bool {
    b[..10] == [0u8; 10] && b[10] == 0xff && b[11] == 0xff
}

/// `net.IP.IsLoopback`: `127.0.0.0/8` for v4 (including v4-in-v6), `::1` for v6.
pub fn is_loopback_ip(b: &[u8; 16]) -> bool {
    if is_v4_in_v6(b) {
        return b[12] == 127;
    }
    *b == Ipv6Addr::LOCALHOST.octets()
}

impl Addr {
    /// `Addr.BitLen`: 32 or 128. An [`Addr`] from [`parse_addr`] is never the zero `Addr`, so the
    /// `0` case is unreachable here — noted because [`prefix_from`] uses it to decide validity.
    pub fn bit_len(&self) -> u8 {
        if self.is4 { 32 } else { 128 }
    }

    /// `Addr.Is6`. netip counts a v4-mapped address as IPv6, which is the whole reason
    /// `::ffff:1.2.3.4/120` and `1.2.3.4/24` are different prefixes.
    pub fn is6(&self) -> bool { !self.is4 }

    /// `Addr.Zone` — the scope text, empty when there is none.
    pub fn zone(&self) -> &str { &self.zone }

    /// `Addr.hasZone`, the private check that makes `Prefix.Contains` refuse a zoned address.
    pub fn has_zone(&self) -> bool { !self.zone.is_empty() }

    /// `Addr.Is4In6`: `Is6()` plus the `::ffff:0:0/96` shape. The byte test is the same one
    /// [`is_v4_in_v6`] runs, because netip's `hi == 0 && lo >> 32 == 0xffff` is exactly "first ten
    /// bytes zero, then ffff".
    pub fn is4in6(&self) -> bool { !self.is4 && is_v4_in_v6(&self.bytes) }

    /// `Addr.Unmap`: drop the `::ffff:` prefix, keeping everything else untouched.
    pub fn unmap(&self) -> Addr {
        if self.is4in6() {
            let mut out = self.clone();
            out.is4 = true;
            out.zone.clear();
            return out;
        }
        self.clone()
    }

    /// `Addr.IsLoopback`: `127.0.0.0/8` — v4-mapped included, because Go unmaps first — and the v6
    /// `::1`. Not the same question as [`is_loopback_ip`], which answers it for a `net.IP`.
    pub fn is_loopback(&self) -> bool {
        let ip = self.unmap();
        if ip.is4 {
            return ip.bytes[12] == 127;
        }
        ip.bytes == Ipv6Addr::LOCALHOST.octets()
    }

    /// `netip.withoutZone`: prefixes never carry a scope.
    fn without_zone(&self) -> Addr {
        let mut out = self.clone();
        out.zone.clear();
        out
    }

    /// `Addr.String`. Four printings, chosen by family and shape, and the v4-in-v6 one is the case
    /// that differs from [`ip_string`] — netip keeps the `::ffff:` and dots the tail.
    pub fn string(&self) -> String {
        if self.is4 {
            return dotted(&self.bytes[12..16]);
        }
        if self.is4in6() {
            return format!("::ffff:{}", dotted(&self.bytes[12..16]));
        }
        let mut out = Ipv6Addr::from(self.bytes).to_string();
        if !self.zone.is_empty() {
            out.push('%');
            out.push_str(&self.zone);
        }
        out
    }
}

/// The dotted quad Go prints for four octets.
fn dotted(b: &[u8]) -> String {
    Ipv4Addr::new(b[0], b[1], b[2], b[3]).to_string()
}

/// `netip.Prefix`: an [`Addr`] plus a bit count, stored the way netip stores it.
///
/// netip keeps `bitsPlusOne` rather than `bits` so that the zero `Prefix` is the *invalid* one
/// (`Bits()` then reports -1). The port keeps the same field for the same reason: `normalizeIPRanges`
/// has to be able to tell "no range configured" from "0.0.0.0/0", and both have a zero bit count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prefix {
    addr: Addr,
    bits_plus_one: u8,
}

impl Default for Prefix {
    fn default() -> Self {
        Prefix {
            addr: Addr { bytes: [0u8; 16], is4: false, zone: String::new() },
            bits_plus_one: 0,
        }
    }
}

/// `netip.PrefixFrom`.
///
/// `PrefixFrom` silently downgrades an out-of-range request to the invalid prefix instead of
/// erroring, which is why [`Prefix::bits`] returns `i16` and can be `-1`.
pub fn prefix_from(addr: Addr, bits: i16) -> Prefix {
    let mut out = Prefix { addr: addr.without_zone(), bits_plus_one: 0 };
    // The `!ip.isZero()` half of Go's test cannot fail here: an Addr only exists once it parsed.
    if bits >= 0 && bits <= i16::from(addr.bit_len()) {
        out.bits_plus_one = bits as u8 + 1;
    }
    out
}

impl Prefix {
    /// `Prefix.Addr` — the address *as given*, not masked. [`Prefix::string`] prints this one.
    pub fn addr(&self) -> &Addr { &self.addr }

    /// `Prefix.Bits`: `-1` for an invalid prefix.
    pub fn bits(&self) -> i16 { i16::from(self.bits_plus_one) - 1 }

    /// `Prefix.IsValid`.
    pub fn is_valid(&self) -> bool { self.bits_plus_one > 0 }

    /// `Prefix.Masked`: the same range with the host bits cleared. This is what the access policy
    /// stores, so that `10.0.0.7/8` and `10.0.0.0/8` come out as one entry.
    pub fn masked(&self) -> Prefix {
        if !self.is_valid() {
            return Prefix::default();
        }
        let bits = self.bits();
        let mut addr = self.addr.clone();
        // `Addr.Prefix` masks the 128-bit value, and a v4 address sits in the *last* 32 bits, so the
        // effective cut is 96 bits further along than the prefix length.
        // `bits` is >= 0 here: an invalid prefix returned above, and `PrefixFrom` only accepts a
        // in-range length.
        clear_low_bits(&mut addr.bytes, bits as usize + if addr.is4 { 96 } else { 0 });
        prefix_from(addr, bits)
    }

    /// `Prefix.Contains`.
    ///
    /// The family test comes first, exactly as netip orders it: `0.0.0.0/0` (v4) never holds a v6
    /// address, `::/0` never holds a plain v4 one, and a v4-mapped address only ever matches a v6
    /// prefix. A zoned probe is refused outright, because prefixes have their zones stripped and a
    /// scope cannot be compared against anything.
    pub fn contains(&self, ip: &Addr) -> bool {
        if !self.is_valid() || ip.has_zone() {
            return false;
        }
        if self.addr.bit_len() != ip.bit_len() {
            return false;
        }
        let bits = self.bits() as usize;
        if ip.is4 {
            // netip xors the two halves and shifts; the last four bytes are where v4 lives.
            return first_bits_equal(&ip.bytes[12..16], &self.addr.bytes[12..16], bits);
        }
        first_bits_equal(&ip.bytes, &self.addr.bytes, bits)
    }

    /// `Prefix.String`, including the literal Go uses for an invalid prefix.
    pub fn string(&self) -> String {
        if !self.is_valid() {
            return "invalid Prefix".to_string();
        }
        format!("{}/{}", self.addr.string(), self.bits())
    }
}

/// Zero the low `128 - bits` bits of a 16-byte address — the `mask6` half of `netip.Addr.Prefix`.
fn clear_low_bits(b: &mut [u8; 16], bits: usize) {
    for (i, byte) in b.iter_mut().enumerate() {
        let start = i * 8;
        if start >= bits {
            *byte = 0;
        } else if start + 8 > bits {
            *byte &= !(0xffu8 >> (bits - start));
        }
    }
}

/// Do the first `bits` bits of two equal-length byte strings agree?
fn first_bits_equal(a: &[u8], b: &[u8], bits: usize) -> bool {
    for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
        let start = i * 8;
        if start >= bits {
            return true;
        }
        if start + 8 <= bits {
            if x != y {
                return false;
            }
            continue;
        }
        let mask = !(0xffu8 >> (bits - start));
        return (x & mask) == (y & mask);
    }
    true
}

/// `netip.ParsePrefix`. The error is the whole sentence Go returned — `netip.ParsePrefix("…"): …` —
/// because `normalizeIPRange` puts it verbatim into an API message.
pub fn parse_prefix(s: &str) -> Result<Prefix, String> {
    let i = match s.rfind('/') {
        Some(i) => i,
        None => return Err(prefix_error(s, "no '/'".to_string())),
    };
    let ip_part = &s[..i];
    let addr = match parse_addr(ip_part) {
        Ok(a) => a,
        Err(e) => return Err(prefix_error(s, e.display(ip_part))),
    };
    // "IPv6 zones are not allowed: https://go.dev/issue/51899" — and it is checked before the bits,
    // so `fe80::1%eth0/999` blames the zone.
    if addr.is6() && addr.has_zone() {
        return Err(prefix_error(s, "IPv6 zones cannot be present in a prefix".to_string()));
    }
    let bits_str = &s[i + 1..];
    // "strconv.Atoi accepts a leading sign and leading zeroes, but we don't want that." Note the
    // range is `1`..=`9`: a multi-character bit count may not start with `0`.
    let bb = bits_str.as_bytes();
    if bb.len() > 1 && !(b'1'..=b'9').contains(&bb[0]) {
        return Err(prefix_error(s, bad_bits(bits_str)));
    }
    let bits = match go_atoi(bits_str) {
        Some(v) => v,
        None => return Err(prefix_error(s, bad_bits(bits_str))),
    };
    let max_bits: i32 = if addr.is6() { 128 } else { 32 };
    if bits < 0 || bits > max_bits {
        return Err(prefix_error(s, "prefix length out of range".to_string()));
    }
    Ok(prefix_from(addr, bits as i16))
}

fn prefix_error(in_: &str, msg: String) -> String {
    format!("netip.ParsePrefix({}): {}", go_quote(in_), msg)
}

fn bad_bits(rest: &str) -> String {
    format!("bad bits after slash: {}", go_quote(rest))
}

/// `strconv.Atoi`, truncated to what a prefix length can be: an optional sign, then digits only, and
/// `None` for anything else (Go's error return).
fn go_atoi(s: &str) -> Option<i32> {
    let (neg, digits) = match s.as_bytes().first() {
        Some(b'+') => (false, &s[1..]),
        Some(b'-') => (true, &s[1..]),
        _ => (false, s),
    };
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut val: i64 = 0;
    for c in digits.bytes() {
        val = val * 10 + i64::from(c - b'0');
        if val > i64::from(i32::MAX) {
            return None;
        }
    }
    Some(if neg { -val } else { val } as i32)
}
