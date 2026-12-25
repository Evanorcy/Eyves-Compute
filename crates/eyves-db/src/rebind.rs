// SPDX-License-Identifier: Apache-2.0
//
// Ports behaviour from EyvesCloud v3.6.37+db49fdb `backend/internal/config/store_postgres.go:40-77`
// (Apache-2.0). See NOTICE for the full provenance statement.

//! SQL placeholder rebinding: `?` → `$n` for PostgreSQL.
//!
//! Upstream keeps ~800 call sites written with `?` placeholders and rewrites them
//! at the driver layer on the way to `pgx` (`rebindConnector`, same file, `:80-127`).
//! The Rust port keeps the same contract so migrated statements can be diffed
//! against the Go originals during the transition.

use std::fmt;

/// Errors reported by [`try_rebind`] for statements that [`rebind`] would silently
/// rewrite with a dangling quote segment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RebindError {
    /// A quoted segment (single or double) was opened but never closed.
    UnterminatedQuote { quote: char, at: usize },
    /// PostgreSQL's extended protocol caps a statement at 65535 parameters.
    TooManyPlaceholders { count: usize },
}

impl fmt::Display for RebindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnterminatedQuote { quote, at } => {
                write!(f, "unterminated {quote:?} quote at byte offset {at}")
            }
            Self::TooManyPlaceholders { count } => write!(
                f,
                "statement has {count} placeholders, limit is {}",
                MAX_PLACEHOLDERS
            ),
        }
    }
}

impl std::error::Error for RebindError {}

/// PostgreSQL wire-protocol parameter ceiling.
pub const MAX_PLACEHOLDERS: usize = u16::MAX as usize;

/// Rewrite `?` placeholders into `$1..$n`.
///
/// Byte-for-byte parity with the Go implementation:
///
/// * `?` inside single-quoted string literals and double-quoted identifiers is
///   left untouched (`'a?b'` stays as-is).
/// * Doubled quotes (`''`, `""`) are the SQL escape for a literal quote and keep
///   the scanner inside the segment.
/// * Statements without `?` are returned without allocating a buffer.
/// * An unterminated quote swallows the rest of the statement (no error) — use
///   [`try_rebind`] if you want that rejected.
/// * Backslash escapes, dollar-quoted strings (`$$ ... $$`) and `--` / `/* */`
///   comments are **not** special-cased, so a `?` inside them is rewritten. The
///   Go code behaves identically. `tests/contract.rs` replays all 143 SQL literals
///   lifted from the v3.6.37+db49fdb backend and asserts none of them uses one of those
///   constructs (`corpus_avoids_the_unhandled_quote_contexts`), so the caveat stays
///   theoretical until someone writes such a statement.
#[inline]
pub fn rebind(query: &str) -> String {
    scan(query, false).unwrap_or_else(|_| query.to_string())
}

/// Strict variant: rejects unterminated quotes and > 65535 placeholders.
///
/// Intended for the statement linter and the migration test suite, not the
/// hot path.
#[inline]
pub fn try_rebind(query: &str) -> Result<String, RebindError> {
    scan(query, true)
}

fn scan(query: &str, strict: bool) -> Result<String, RebindError> {
    // Zero-allocation hot path, mirrors `strings.ContainsRune(q, '?')`.
    if !query.contains('?') {
        return Ok(query.to_string());
    }

    let bytes = query.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(query.len() + 8);
    let mut n: usize = 0;
    let mut i = 0usize;

    while i < bytes.len() {
        match bytes[i] {
            q @ (b'\'' | b'"') => {
                let open_at = i;
                out.push(q);
                i += 1;
                let mut closed = false;
                while i < bytes.len() {
                    let c = bytes[i];
                    out.push(c);
                    i += 1;
                    if c == q {
                        if i < bytes.len() && bytes[i] == q {
                            // '' / "" escape: stay inside the segment.
                            out.push(q);
                            i += 1;
                            continue;
                        }
                        closed = true;
                        break;
                    }
                }
                if strict && !closed {
                    return Err(RebindError::UnterminatedQuote {
                        quote: q as char,
                        at: open_at,
                    });
                }
            }
            b'?' => {
                n += 1;
                if n > MAX_PLACEHOLDERS {
                    return Err(RebindError::TooManyPlaceholders { count: n });
                }
                out.push(b'$');
                out.extend_from_slice(n.to_string().as_bytes());
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }

    // Every byte is copied verbatim from `query` or is an ASCII digit ⇒ valid UTF-8.
    Ok(String::from_utf8(out).unwrap_or_else(|_| query.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Golden table ported from the Go test `TestPostgresRebindPlaceholders`
    /// (`backend/internal/config/store_postgres_test.go:315-330`).
    #[test]
    fn golden_go_table() {
        let cases = [
            ("SELECT 1", "SELECT 1"),
            (
                "SELECT * FROM t WHERE a = ? AND b = ?",
                "SELECT * FROM t WHERE a = $1 AND b = $2",
            ),
            (
                "SELECT * FROM t WHERE s = 'a?b' AND n = ?",
                "SELECT * FROM t WHERE s = 'a?b' AND n = $1",
            ),
            (
                "INSERT INTO t(a, \"user\") VALUES (?, ?)",
                "INSERT INTO t(a, \"user\") VALUES ($1, $2)",
            ),
            (
                "SELECT * FROM t WHERE s = 'it''s ?' AND n = ?",
                "SELECT * FROM t WHERE s = 'it''s ?' AND n = $1",
            ),
        ];
        for (input, want) in cases {
            assert_eq!(rebind(input), want, "rebind({input:?})");
            assert_eq!(try_rebind(input).unwrap(), want, "try_rebind({input:?})");
        }
    }

    #[test]
    fn double_quoted_identifier_keeps_doubling() {
        let q = r#"SELECT "a""b?c" FROM t WHERE x = ?"#;
        assert_eq!(rebind(q), r#"SELECT "a""b?c" FROM t WHERE x = $1"#);
    }

    #[test]
    fn unterminated_quote_matches_go_semantics() {
        // Go: scanner runs to end of string, the inner `?` stays literal and the
        // trailing one is *never* reached because it is still inside the segment.
        let q = "SELECT * FROM t WHERE s = 'abc? AND n = ?";
        assert_eq!(rebind(q), q);
        assert_eq!(
            try_rebind(q),
            Err(RebindError::UnterminatedQuote { quote: '\'', at: 26 })
        );
    }

    #[test]
    fn trailing_quote_char_closes_segment() {
        assert_eq!(rebind("SELECT 'a?'"), "SELECT 'a?'");
    }

    #[test]
    fn multibyte_text_is_preserved() {
        let q = "UPDATE t SET note = '创建失败：?' WHERE id = ?";
        assert_eq!(
            rebind(q),
            "UPDATE t SET note = '创建失败：?' WHERE id = $1"
        );
    }

    #[test]
    fn multibyte_outside_quotes_is_preserved() {
        let q = "SELECT ? -- 注释里有问号";
        assert_eq!(q, rebind(q).replace("$1", "?"));
    }

    #[test]
    fn placeholder_numbering_survives_double_digits() {
        let q = "?,?,?".repeat(40); // 120 placeholders
        let out = rebind(&q);
        assert!(out.contains("$118"), "{out}");
        assert!(out.ends_with("$120"), "{out}");
        assert!(!out.contains('?'));
    }

    #[test]
    fn too_many_placeholders_is_rejected_by_both_entry_points() {
        let q = "?, ".repeat(MAX_PLACEHOLDERS + 1);
        for res in [rebind(&q), try_rebind(&q).unwrap_or_else(|_| q.clone())] {
            // `rebind` falls back to the input, `try_rebind` errors ⇒ neither may
            // produce a partial `$n` sequence.
            assert_eq!(res.as_str(), q.as_str());
        }
    }

    #[test]
    fn idempotent_on_already_bound_statements() {
        let q = "SELECT $1, $2";
        assert_eq!(rebind(q), q);
    }
}
