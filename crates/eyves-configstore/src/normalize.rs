// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/config/config.go`:
//   :2398 DefaultUpdateSourceComponents   (reads `version.Repo`, injected here as a parameter)
//   :2428 retiredDefaultUpdateSources, :2431 isRetiredDefaultUpdateSource
//   :2443 NormalizeUpdateSource
//   :3714 NormalizeLanguage
// and `backend/internal/version/version.go:12` for the built-in repository string.
//
// Differential fixture: crates/eyves-configstore/tests/normalize.csv, recorded and replayed by
// refbackend/internal/config/rustoracle_normalize_test.go. See NOTICE.

//! The two normalisers `metaEntries` runs before it fingerprints anything — and the reason a migrated
//! install's update source is rewritten rather than trusted.
//!
//! Both are *read*-side corrections: the panel stores what the operator last saw, which on an old
//! install is a value this binary no longer accepts. `initConfig` applies them before the config is
//! used, and `store_meta.rs`'s `normalizedTextKey` insists the database ends up holding the corrected
//! text, because the incremental save would otherwise consider the stale row already written (the field
//! evidence for that is in `normalized_text_key`'s own doc comment: 2026-10-22, host .131).
//!
//! ```text
//! NormalizeLanguage        "EN", " en_US ", "english" → "en"; everything else → "zh"
//! NormalizeUpdateSource    blank/unknown platform → built-in; blank owner/repo → built-in;
//!                          a triple equal to a retired built-in default → current built-in;
//!                          blank branch → "main"; blank asset_prefix → "eyvescloud"
//! ```
//!
//! **`version.Repo` is an argument, not a read.** Upstream's `DefaultUpdateSourceComponents` consults the
//! linker-set `version.Repo`; this crate has no process state (see `lib.rs`), so the string arrives as
//! [`UpdateSourceDefaults::repo`] and [`VERSION_REPO`] is the value the shipped binary is built with. Same
//! reason `ssl_paths` takes an [`crate::ssl_paths::SslPathEnv`] and `gofilepath::abs` takes the cwd.
//!
//! **Case-insensitivity is the ASCII-target kind.** Both switches compare against a literal list, so
//! [`eyves_core::gostrings::to_lower_is`] answers them exactly (see RD-25): `GİTHUB` is `github` because
//! U+0130 lowercases into ASCII, `Ａ` is not `a` because it lowercases into a non-ASCII letter, and `ß`
//! never expands. The one place a lowered string has to be *materialised* rather than compared is the
//! built-in repo's platform component — an ASCII build constant, [`VERSION_REPO`] — and that is where
//! the port's `unicode.ToLower` subset is exact.

use eyves_core::cfg_model::UpdateSource;
use eyves_core::gostrings::{to_lower, to_lower_is, trim_space};

/// `version.Repo` (`internal/version/version.go:12`) as this release is built. Overridden at link time
/// by a packager; [`UpdateSourceDefaults::repo`] is how the override reaches these functions.
pub const VERSION_REPO: &str = "codeberg:fenhaolost/eyves-vm-panel";

/// The literal the Go source uses when `version.Repo` carries no `platform:` prefix.
const FALLBACK_PLATFORM: &str = "codeberg";
/// ditto for the owner and repository halves.
const FALLBACK_OWNER: &str = "fenhaolost";
const FALLBACK_REPO: &str = "eyves-vm-panel";

/// `retiredDefaultUpdateSources` (config.go:2426-2428): triples that were some release's **built-in default**,
/// and therefore got written into somebody's `app_meta`. GitHub's `eyves86/eyves-vm-panel` is dead (its
/// Release API answers 404) and the project moved to Codeberg, but changing the built-in default alone
/// does not help an existing install: the precedence is *config over built-in*, so the panel keeps
/// "checking for updates" against the dead repository and reports failure forever — the改了不生效 shape.
///
/// The match is on **all three components at once** (config.go:2430's comment): a machine whose operator
/// deliberately typed `github:someone/else` did choose a third-party source and is left alone, while a
/// triple equal to a retired default means nobody ever chose anything.
const RETIRED_DEFAULT_UPDATE_SOURCES: [(&str, &str, &str); 1] = [("github", "eyves86", "eyves-vm-panel")];

/// The arguments `DefaultUpdateSourceComponents` needs. Only one field today; a struct rather than a bare
/// `&str` so the caller says which knob it is passing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateSourceDefaults<'a> {
    /// `version.Repo`: `platform:owner/repo`, `owner/repo`, or just `owner/repo`.
    pub repo: &'a str,
}

impl<'a> UpdateSourceDefaults<'a> {
    /// The shipped build's components.
    pub fn builtin() -> Self {
        UpdateSourceDefaults { repo: VERSION_REPO }
    }
}

/// `NormalizeLanguage` (config.go:3714): four spellings mean English, everything else — including a
/// typo, an empty string and any other language code — means Chinese.
///
/// **`&[u8]`, not `&str`.** Go's parameter is a `string`, which is a byte sequence, and every primitive
/// this function uses (`trim_space`, `to_lower_is`) is already byte-typed for that reason; a `&str` here
/// would narrow the domain silently, so the caller says `.as_bytes()` instead of the port pretending the
/// gap does not exist (the same asymmetric-argument shape as `goreadfile::read_file`). The *answer* is one
/// of two ASCII literals, so it is a `String` with no loss at all.
///
/// The composition is `strings.ToLower(strings.TrimSpace(language))`, so the blank guard runs *before*
/// the case mapping and an all-blank value is `""` → the default arm → `"zh"`. Trimming is Go's
/// `White_Space` set (`gostrings::trim_space`), which is why `"　en　"` (ideographic spaces) is English
/// while `"en​"` (zero-width space, not blank) is Chinese: the untrimmed tail survives the lowering
/// and matches no case. A lone `0xFF` is neither: Go replaces it with one U+FFFD, which is not blank and
/// not `en`.
pub fn normalize_language(language: &[u8]) -> String {
    let lowered = trim_space(language);
    for english in ["en", "en-us", "en_us", "english"] {
        if to_lower_is(lowered, english.as_bytes()) {
            return "en".to_string();
        }
    }
    "zh".to_string()
}

/// `DefaultUpdateSourceComponents` (config.go:2398): the three parts of the built-in update source, with
/// `version.Repo` supplied by the caller.
///
/// The parse is deliberately narrow and each guard is load-bearing:
///
/// * `strings.Index(raw, ":") > 0` — **greater than zero**, so a repo string starting with `:` keeps the
///   fallback platform and the whole string is then read as `owner/repo`.
/// * `!strings.HasPrefix(raw, "http")` — a `https://github.com/x/y` clone URL must not have its
///   `https` read as a platform, so the colon is left alone and the split falls out to `owner/repo`
///   (which then finds no `/` in the expected place for the scheme part… see the fixture's `http` rows).
/// * An empty platform between `:` and the trimmed text keeps the fallback: `"​:owner/repo"`-style
///   strings (`":o/r"`, `"  :o/r"`) do not produce a blank platform.
/// * Owner and repo are taken from `strings.SplitN(raw, "/", 2)` **after** the colon half was dropped, and
///   each is only accepted when its trimmed form is non-empty — `codeberg:/` keeps the fallback owner and
///   repo rather than storing an empty one.
///
/// The lowered platform is the one materialised `ToLower` in this module, and it is exact: it comes from
/// a build-time ASCII constant. A packager who sets `version.Repo` to text with cased non-ASCII letters
/// would need Go's `unicode.CaseRanges`, which this crate does not carry (RD-25④, NOTICE §6).
pub fn default_update_source_components(defaults: &UpdateSourceDefaults<'_>) -> (String, String, String) {
    let mut platform = FALLBACK_PLATFORM.to_string();
    let mut owner = FALLBACK_OWNER.to_string();
    let mut repo = FALLBACK_REPO.to_string();

    let mut raw = trim_space(defaults.repo.as_bytes());
    if let Some(idx) = byte_index(raw, b':') {
        if idx > 0 && !raw.starts_with(b"http") {
            let candidate = to_lower(trim_space(&raw[..idx]));
            if !candidate.is_empty() {
                platform = owned(candidate);
            }
            raw = trim_space(&raw[idx + 1..]);
        }
    }
    // `strings.SplitN(raw, "/", 2)`: one separator at most, and the remainder keeps any later slashes.
    if let Some(at) = byte_index(raw, b'/') {
        let head = trim_space(&raw[..at]);
        if !head.is_empty() {
            owner = owned(head.to_vec());
        }
        let tail = trim_space(&raw[at + 1..]);
        if !tail.is_empty() {
            repo = owned(tail.to_vec());
        }
    }
    (platform, owner, repo)
}

/// `string(v)` over bytes that came out of a Go string. Lossy rather than `from_utf8` because a stored
/// config value may hold raw invalid UTF-8 — the shape [`crate::store_meta`]'s fixture rows carry — and Go
/// neither validates nor repairs it on this path.
fn owned(bytes: Vec<u8>) -> String {
    String::from_utf8_lossy(&bytes).into_owned()
}

/// `strings.Index(s, sep)` for a one-byte separator: the **byte** position, which for `:` and `/` is also
/// what Go's `Index` returns — never a character index, and never the position of a look-alike rune.
fn byte_index(haystack: &[u8], needle: u8) -> Option<usize> {
    haystack.iter().position(|&b| b == needle)
}

/// `isRetiredDefaultUpdateSource` (config.go:2431): does this exact triple equal some release's built-in
/// default? No trimming, no case folding — both callers have already produced the comparable form, and
/// adding a second normalisation here would silently widen the migration.
pub fn is_retired_default_update_source(platform: &str, owner: &str, repo: &str) -> bool {
    RETIRED_DEFAULT_UPDATE_SOURCES
        .iter()
        .any(|&(p, o, r)| p == platform && o == owner && r == repo)
}

/// `NormalizeUpdateSource` (config.go:2443): fill in what the operator left blank, then migrate a
/// retired built-in default to the current one.
///
/// Order matters and every step is visible in the stored row:
///
/// 1. The platform is lower-cased and trimmed and then **replaced unless it is one of the four known
///    platforms** — so `GitHub` survives, `gittea` does not, and the surviving value is one of the four
///    literals rather than whatever case the operator typed.
/// 2. A blank owner/repo falls back to the built-in pair, but a non-blank one keeps its **untrimmed**
///    text: Go only tests `TrimSpace(...) == ""`. That is visible in `app_meta`, because these five keys
///    are `normalizedTextKey` entries whose stored value is the string as-is.
/// 3. The retired-default check runs *after* the fallbacks, on the platform as normalised and the
///    owner/repo as trimmed, which is what makes a machine that never chose a source migrate while a
///    machine that typed the dead triple by hand as a third-party source also migrates (same answer, and
///    the triple is the one that cannot work anyway).
/// 4. Branch and asset prefix get their literals last, so a retired-source migration cannot leave them
///    blank.
pub fn normalize_update_source(source: &UpdateSource, defaults: &UpdateSourceDefaults<'_>) -> UpdateSource {
    let (def_platform, def_owner, def_repo) = default_update_source_components(defaults);
    let mut u = source.clone();

    let trimmed_platform = trim_space(u.platform.as_bytes());
    u.platform = if to_lower_is(trimmed_platform, b"github")
        || to_lower_is(trimmed_platform, b"codeberg")
        || to_lower_is(trimmed_platform, b"gitee")
        || to_lower_is(trimmed_platform, b"gitlab")
    {
        // The lowered form of one of four ASCII literals is that literal.
        owned(to_lower(trimmed_platform))
    } else {
        def_platform.clone()
    };

    if trim_space(u.owner.as_bytes()).is_empty() {
        u.owner = def_owner.clone();
    }
    if trim_space(u.repo.as_bytes()).is_empty() {
        u.repo = def_repo.clone();
    }
    if is_retired_default_update_source(
        &u.platform,
        &owned(trim_space(u.owner.as_bytes()).to_vec()),
        &owned(trim_space(u.repo.as_bytes()).to_vec()),
    ) {
        u.platform = def_platform;
        u.owner = def_owner;
        u.repo = def_repo;
    }
    if trim_space(u.branch.as_bytes()).is_empty() {
        u.branch = "main".to_string();
    }
    if trim_space(u.asset_prefix.as_bytes()).is_empty() {
        u.asset_prefix = "eyvescloud".to_string();
    }
    u
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(platform: &str, owner: &str, repo: &str, branch: &str, prefix: &str) -> UpdateSource {
        UpdateSource {
            platform: platform.to_string(),
            owner: owner.to_string(),
            repo: repo.to_string(),
            branch: branch.to_string(),
            token: String::new(),
            asset_prefix: prefix.to_string(),
        }
    }

    fn defaults(repo: &str) -> UpdateSourceDefaults<'_> {
        UpdateSourceDefaults { repo }
    }

    #[test]
    fn language_has_four_spellings_of_english() {
        for english in ["en", "EN", " en_US ", "en-us", "EN-US", "en_us", "ENGLISH", "English", "en\u{3000}"] {
            assert_eq!(normalize_language(english.as_bytes()), "en", "{english}");
        }
        // Blank is not English, and neither is a code that merely starts with one.
        for other in ["", " ", "\u{a0}", "zh", "enx", "ja", "ＥＮ"] {
            assert_eq!(normalize_language(other.as_bytes()), "zh", "{other}");
        }
        // Trailing ASCII blank *is* trimmed, so this one is English; a zero-width space is not blank, so
        // it survives the trim and matches nothing.
        assert_eq!(normalize_language("en ".as_bytes()), "en");
        assert_eq!(normalize_language("en\u{200b}".as_bytes()), "zh");
        // U+0130 lowers *into* ASCII: `ＥＮ` cannot match, but a lowered `İ` is the ASCII letter `i` — close
        // enough to show the special case is carried, and still not a language code.
        assert_eq!(normalize_language("\u{130}".as_bytes()), "zh");
        // A byte that is not UTF-8 at all is legal input here, and Go's replacement rune matches nothing.
        assert_eq!(normalize_language(&[0xffu8]), "zh");
        assert_eq!(normalize_language(b"e\xffn"), "zh");
    }

    #[test]
    fn components_parse_the_builtin_repo() {
        assert_eq!(
            default_update_source_components(&defaults(VERSION_REPO)),
            ("codeberg".to_string(), "fenhaolost".to_string(), "eyves-vm-panel".to_string())
        );
        // A leading colon is not a platform (`idx > 0`), so the fallback stands.
        assert_eq!(
            default_update_source_components(&defaults(":fenhaolost/x")).0,
            FALLBACK_PLATFORM.to_string()
        );
        // `http` guards a clone URL's scheme, but the guard only skips the *platform* half: the split
        // still runs on the whole string, so a URL reads as owner `https:` + repo `/github.com/a/b`.
        let (p, o, r) = default_update_source_components(&defaults("https://github.com/a/b"));
        assert_eq!((p.as_str(), o.as_str(), r.as_str()), (FALLBACK_PLATFORM, "https:", "/github.com/a/b"));
        // Blank halves keep their fallbacks.
        assert_eq!(
            default_update_source_components(&defaults("gitee: / ")).1,
            FALLBACK_OWNER.to_string()
        );
        // Only the first slash splits, so a path-ish tail stays one repository name.
        assert_eq!(
            default_update_source_components(&defaults("GITLAB:o/a/b")).0,
            "gitlab".to_string()
        );
        assert_eq!(
            default_update_source_components(&defaults("codeberg:x/y")).2,
            "y".to_string()
        );
        // U+0130 is the one non-ASCII letter Go's `ToLower` maps *into* ASCII (RD-25's closed form), so a
        // build constant spelled with it really does yield the ASCII platform `i`; U+0131 is already lower
        // and stays itself. Both answers are exact, which is why these two rows are in the corpus — and why
        // a fullwidth-cased `version.Repo` is not (its `Ｇ`→`ｇ` needs CaseRanges, which this crate refuses).
        assert_eq!(
            default_update_source_components(&defaults("\u{130}:owner/repo")).0,
            "i".to_string()
        );
        assert_eq!(
            default_update_source_components(&defaults("\u{131}:owner/repo")).0,
            "\u{131}".to_string()
        );
    }

    #[test]
    fn retired_default_source_is_migrated_but_a_chosen_one_is_not() {
        let d = defaults(VERSION_REPO);
        // The dead GitHub default, spelled however an old install stored it.
        let dead = normalize_update_source(&source("github", "eyves86", "eyves-vm-panel", "", ""), &d);
        assert_eq!(
            (dead.platform.as_str(), dead.owner.as_str(), dead.repo.as_str()),
            ("codeberg", "fenhaolost", "eyves-vm-panel")
        );
        assert_eq!(dead.branch, "main");
        assert_eq!(dead.asset_prefix, "eyvescloud");
        // Same platform, different owner: a deliberate third-party source, untouched.
        let other = normalize_update_source(&source("github", "someone", "else", "dev", "pkg"), &d);
        assert_eq!((other.platform.as_str(), other.owner.as_str(), other.repo.as_str()), ("github", "someone", "else"));
        assert_eq!(other.branch, "dev");
        // An unknown platform is not kept: the switch has four answers and a fifth falls back.
        let unknown = normalize_update_source(&source("gittea", "o", "r", "b", "p"), &d);
        assert_eq!(unknown.platform, FALLBACK_PLATFORM);
        assert_eq!(unknown.owner, "o");
        // Non-blank halves keep their untrimmed bytes, which is what the stored row shows.
        let spaced = normalize_update_source(&source("", " x ", " y ", "", ""), &d);
        assert_eq!((spaced.owner.as_str(), spaced.repo.as_str()), (" x ", " y "));
        // The switch's four answers are ASCII literals, so a platform that lowercases *within* non-ASCII
        // matches nothing and falls back — the port needs no case table to get that right, because the
        // lowered text is only ever tested here, never stored. `GİTHUB` is the opposite case: U+0130 does
        // reach ASCII, so it lands on the literal `github` rather than on the text the operator typed.
        assert_eq!(normalize_update_source(&source("\u{ff27}it\u{ff48}ub", "o", "r", "b", "p"), &d).platform, FALLBACK_PLATFORM);
        assert_eq!(normalize_update_source(&source("codeber\u{ff47}", "o", "r", "b", "p"), &d).platform, FALLBACK_PLATFORM);
        assert_eq!(normalize_update_source(&source("G\u{130}THUB", "o", "r", "b", "p"), &d).platform, "github");
    }

    #[test]
    fn retired_lookup_is_exact_and_unnormalised() {
        assert!(is_retired_default_update_source("github", "eyves86", "eyves-vm-panel"));
        assert!(!is_retired_default_update_source("GitHub", "eyves86", "eyves-vm-panel"));
        assert!(!is_retired_default_update_source(" github", "eyves86", "eyves-vm-panel"));
        assert!(!is_retired_default_update_source("github", "eyves86", "eyves-vm-panel "));
        assert!(!is_retired_default_update_source("", "", ""));
    }
}
