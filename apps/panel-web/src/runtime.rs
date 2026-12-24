// SPDX-License-Identifier: Apache-2.0

//! Async helpers used by the motion components.

/// Resolution the count-up and terminal drivers tick at.
///
/// 16ms ≈ 60fps. Ticking faster buys nothing and re-renders the subtree; slower
/// reads as jank on a 120Hz panel.
pub const FRAME_MS: i32 = 16;

/// Frames for the `slow` token (320ms).
pub const FRAMES_SLOW: u32 = 20;

/// Ease-out cubic: fast start, gentle landing — the numeric counterpart of
/// `--ease-decelerate`.
pub fn ease_out_cubic(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Linear interpolation with the easing curve applied.
pub fn tween(from: f64, to: f64, t: f64) -> f64 {
    from + (to - from) * ease_out_cubic(t)
}

/// Sleep that works in the browser (timer promise) and on the host (busy-wait is
/// never used in tests, so host just parks the thread).
#[cfg(target_arch = "wasm32")]
pub async fn sleep_ms(ms: i32) {
    use wasm_bindgen::prelude::*;
    use wasm_bindgen_futures::JsFuture;

    let p = js_sys::Promise::new(&mut |resolve, _reject| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        } else {
            let _ = resolve.call0(&JsValue::NULL);
        }
    });
    let _ = JsFuture::from(p).await;
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn sleep_ms(ms: i32) {
    // Only reachable from host unit tests, which never drive animation.
    std::thread::sleep(std::time::Duration::from_millis(ms as u64));
}

/// Thousands-separated integer (truncated), the way the legacy panel prints counts.
pub fn fmt_int(v: f64) -> String {
    let neg = v < 0.0;
    let s = v.abs().floor().to_string();
    if s.len() <= 3 {
        return if neg { format!("-{s}") } else { s };
    }
    // 12345 -> "12,345": the first group is len % 3 digits, or 3 when it divides.
    let lead = match s.len() % 3 {
        0 => 3,
        n => n,
    };
    let mut out = String::with_capacity(s.len() + s.len() / 3 + 1);
    if neg {
        out.push('-');
    }
    out.push_str(&s[..lead]);
    for chunk in s[lead..].as_bytes().chunks(3) {
        out.push(',');
        out.push_str(std::str::from_utf8(chunk).unwrap_or_default());
    }
    out
}

/// Fixed-point with grouping, e.g. `1,234.56`. Rounds half away from zero.
pub fn fmt_fixed(v: f64, decimals: u8) -> String {
    if decimals == 0 {
        return fmt_int(v.round());
    }
    let scale = 10f64.powi(decimals as i32);
    let scaled = (v * scale).round().abs();
    let whole = (scaled / scale).floor();
    let frac = (scaled - whole * scale).round() as i64;
    format!(
        "{}{}.{:0width$}",
        if v < 0.0 { "-" } else { "" },
        fmt_int(whole),
        frac,
        width = decimals as usize
    )
}

/// Compact relative age from microseconds, matching the "3 天前" style used by the
/// legacy list.
pub fn rel_age(created_us: i64, now_us: i64) -> String {
    let d = (now_us - created_us).max(0);
    const MIN: i64 = 60_000_000;
    const HOUR: i64 = 60 * MIN;
    const DAY: i64 = 24 * HOUR;
    match d {
        0..MIN => "刚刚".to_string(),
        MIN..HOUR => format!("{} 分钟前", d / MIN),
        HOUR..DAY => format!("{} 小时前", d / HOUR),
        _ => format!("{} 天前", d / DAY),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_endpoints_and_monotonicity() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert!(ease_out_cubic(-5.0) == 0.0 && ease_out_cubic(9.0) == 1.0, "must clamp");
        let mut prev = -1.0;
        for i in 0..=100 {
            let v = ease_out_cubic(i as f64 / 100.0);
            assert!(v >= prev, "not monotonic at {i}");
            prev = v;
        }
        // Decelerate: more than half the distance is covered in the first half.
        assert!(ease_out_cubic(0.5) > 0.5);
    }

    #[test]
    fn int_grouping() {
        assert_eq!(fmt_int(0.0), "0");
        assert_eq!(fmt_int(999.0), "999");
        assert_eq!(fmt_int(1000.0), "1,000");
        assert_eq!(fmt_int(1_234_567.0), "1,234,567");
        assert_eq!(fmt_int(-42_000.0), "-42,000");
    }

    #[test]
    fn fixed_grouping() {
        assert_eq!(fmt_fixed(1234.5, 1), "1,234.5");
        assert_eq!(fmt_fixed(3.42, 2), "3.42");
        assert_eq!(fmt_fixed(0.5, 2), "0.50");
        assert_eq!(fmt_fixed(99.9, 0), "100");
        assert_eq!(fmt_fixed(-1500.25, 2), "-1,500.25");
    }

    #[test]
    fn age_buckets() {
        let now = 1_798_040_527_000_000;
        assert_eq!(rel_age(now, now), "刚刚");
        assert_eq!(rel_age(now - 5 * 60_000_000, now), "5 分钟前");
        assert_eq!(rel_age(now - 3 * 3_600_000_000, now), "3 小时前");
        assert_eq!(rel_age(now - 74 * 3_600_000_000, now), "3 天前");
        assert_eq!(rel_age(now + 1_000_000, now), "刚刚", "future clock skew clamps");
    }
}
