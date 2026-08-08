#![no_std]
#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
//! `tpt-zero-glob`: a small, `#![no_std]` glob matcher.
//!
//! Supports the common shell-style wildcards:
//! - `*` — match any sequence of characters (within a single path segment).
//! - `?` — match exactly one character.
//! - `**` — match across path separators (zero or more segments).
//! - `[...]` — a character class. Ranges (`a-z`), negation (`[!...]`), and
//!   individual characters are supported.
//! - `\` — escapes the next character so it is matched literally: `\*` matches
//!   a literal `*`, `\?` a literal `?`, `\[` a literal `[`, and `\\` a literal
//!   `\`. A trailing backslash (one with no following character) matches a
//!   literal `\`. Escaping is only applied at the top level of the pattern, not
//!   inside `[...]` classes.
//!
//! `{a,b}` alternation is **deferred to v0.2**.
//!
//! - [`matches()`] / [`matches_str`] — one-shot compile-and-match helpers.
//! - [`Pattern::compile`] — parse a glob once and reuse it via [`Pattern::matches`].
//!
//! Matching is byte-oriented (so it works on arbitrary byte slices in
//! `no_std`); for text paths pass `&[u8]` obtained from `str::as_bytes`.
//!
//! The matcher is a backtracking recursion bounded by a depth limit
//! (currently 512) to keep it from overflowing the stack on pathological
//! or adversarial patterns (e.g. `a*a*a*…*b`); patterns longer than that limit
//! are treated as non-matching.
//! The matcher walks the pattern and text bytes directly (no intermediate
//! allocation), so it works without a heap allocator even for arbitrarily
//! long patterns.

/// A compiled glob pattern. Compiling only borrows the pattern bytes — there
/// is no separate AST, so this is essentially free and needs no heap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pattern<'a> {
    bytes: &'a [u8],
}

impl<'a> Pattern<'a> {
    /// Compile a glob pattern from bytes.
    #[inline]
    pub fn compile(pattern: &'a [u8]) -> Pattern<'a> {
        Pattern { bytes: pattern }
    }

    /// Compile a glob pattern from a `&str`.
    #[inline]
    pub fn compile_str(pattern: &'a str) -> Pattern<'a> {
        Pattern {
            bytes: pattern.as_bytes(),
        }
    }

    /// Match `text` (a byte slice) against the compiled pattern.
    #[inline]
    pub fn matches(&self, text: &[u8]) -> bool {
        do_match(self.bytes, text)
    }

    /// Match `text` (a `&str`) against the compiled pattern.
    #[inline]
    pub fn matches_str(&self, text: &str) -> bool {
        do_match(self.bytes, text.as_bytes())
    }
}

/// Convenience: compile `pattern` and match `text` in one call.
#[inline]
pub fn matches(pattern: &[u8], text: &[u8]) -> bool {
    do_match(pattern, text)
}

/// Convenience: compile a `&str` pattern and match a `&str` text in one call.
#[inline]
pub fn matches_str(pattern: &str, text: &str) -> bool {
    do_match(pattern.as_bytes(), text.as_bytes())
}

/// Maximum recursion depth of the backtracking matcher. A malicious or
/// accidentally quadratic pattern (e.g. `a*a*a*…*b`) can otherwise drive the
/// recursion arbitrarily deep and overflow the stack; capping the depth bounds
/// both the stack usage and the per-call work to a safe constant.
const MAX_GLOB_DEPTH: usize = 512;

/// Recursive backtracking matcher: `pat` against `text`, operating directly
/// on the byte slices (no intermediate allocation). `depth` is the current
/// recursion depth and is capped by [`MAX_GLOB_DEPTH`].
fn do_match(pat: &[u8], txt: &[u8]) -> bool {
    do_match_depth(pat, txt, 0)
}

fn do_match_depth(pat: &[u8], txt: &[u8], depth: usize) -> bool {
    if depth > MAX_GLOB_DEPTH {
        return false;
    }
    if pat.is_empty() {
        return txt.is_empty();
    }

    // `**` — matches zero or more whole path segments, optionally followed
    // by a `/` and more pattern.
    if pat.len() >= 2 && pat[0] == b'*' && pat[1] == b'*' && (pat.len() == 2 || pat[2] == b'/') {
        let after = &pat[2..];
        let rest: &[u8] = if after.first() == Some(&b'/') {
            &after[1..]
        } else {
            after
        };
        if rest.is_empty() {
            // Nothing follows `**`: it consumes everything remaining.
            return true;
        }
        if do_match_depth(rest, txt, depth + 1) {
            // Zero segments consumed.
            return true;
        }
        let mut i = 0;
        while i < txt.len() {
            if txt[i] == b'/' && do_match_depth(pat, &txt[i + 1..], depth + 1) {
                return true;
            }
            i += 1;
        }
        return false;
    }

    match pat[0] {
        b'\\' => {
            // Escape: match the next pattern byte verbatim. A trailing
            // backslash (no following byte) matches a literal `\`.
            let esc = if pat.len() >= 2 { pat[1] } else { b'\\' };
            let rest = if pat.len() >= 2 { &pat[2..] } else { &pat[1..] };
            !txt.is_empty() && txt[0] == esc && do_match_depth(rest, &txt[1..], depth + 1)
        }
        b'*' => {
            // Matches any run of bytes within this segment (never crosses `/`).
            let mut i = 0;
            loop {
                if do_match_depth(&pat[1..], &txt[i..], depth + 1) {
                    return true;
                }
                if i >= txt.len() || txt[i] == b'/' {
                    return false;
                }
                i += 1;
            }
        }
        b'?' => {
            !txt.is_empty() && txt[0] != b'/' && do_match_depth(&pat[1..], &txt[1..], depth + 1)
        }
        b'[' => {
            let (matched, consumed) = class_match(pat, txt.first().copied());
            matched && do_match_depth(&pat[consumed..], &txt[1..], depth + 1)
        }
        b'/' => {
            !txt.is_empty() && txt[0] == b'/' && do_match_depth(&pat[1..], &txt[1..], depth + 1)
        }
        c => !txt.is_empty() && txt[0] == c && do_match_depth(&pat[1..], &txt[1..], depth + 1),
    }
}

/// Parse the `[...]` class at `pat[0]` (`pat[0]` must be `[`) and, if `byte`
/// is `Some`, test it for membership. Returns `(matched, consumed)` where
/// `consumed` is the number of pattern bytes making up the class (from `[`
/// through the closing `]`, inclusive).
fn class_match(pat: &[u8], byte: Option<u8>) -> (bool, usize) {
    let mut i = 1;
    let negated = if i < pat.len() && (pat[i] == b'!' || pat[i] == b'^') {
        i += 1;
        true
    } else {
        false
    };
    let mut hit = false;
    while i < pat.len() && pat[i] != b']' {
        let a = pat[i];
        if i + 2 < pat.len() && pat[i + 1] == b'-' && pat[i + 2] != b']' {
            let z = pat[i + 2];
            if let Some(b) = byte {
                if a <= b && b <= z {
                    hit = true;
                }
            }
            i += 3;
        } else {
            if let Some(b) = byte {
                if a == b {
                    hit = true;
                }
            }
            i += 1;
        }
    }
    if i < pat.len() {
        i += 1; // consume ']'
    }
    let matched = match byte {
        Some(_) => hit != negated,
        None => false,
    };
    (matched, i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal() {
        assert!(matches_str("foo", "foo"));
        assert!(!matches_str("foo", "bar"));
    }

    #[test]
    fn star() {
        assert!(matches_str("f*", "foo"));
        assert!(matches_str("*o", "foo"));
        assert!(matches_str("*", "anything"));
        assert!(matches_str("f*o", "foo"));
        assert!(!matches_str("a*", "ba"));
    }

    #[test]
    fn qmark() {
        assert!(matches_str("f?o", "foo"));
        assert!(!matches_str("f?o", "fo"));
        assert!(!matches_str("f?o", "fooo"));
    }

    #[test]
    fn class_basic() {
        assert!(matches_str("[abc]", "b"));
        assert!(!matches_str("[abc]", "d"));
        assert!(matches_str("[a-z]", "m"));
        assert!(!matches_str("[a-z]", "M"));
    }

    #[test]
    fn class_negated() {
        assert!(matches_str("[!0-9]", "a"));
        assert!(!matches_str("[!0-9]", "5"));
    }

    #[test]
    fn segments() {
        assert!(matches_str("src/*.rs", "src/lib.rs"));
        assert!(!matches_str("src/*.rs", "src/a/b.rs"));
        assert!(matches_str("a/b/c", "a/b/c"));
        assert!(!matches_str("a/b", "a/b/c"));
    }

    #[test]
    fn starstar() {
        assert!(matches_str("src/**/*.rs", "src/lib.rs"));
        assert!(matches_str("src/**/*.rs", "src/a/b/c.rs"));
        assert!(matches_str("**", "a/b/c/d"));
        assert!(matches_str("a/**/z", "a/b/c/z"));
        assert!(!matches_str("a/**/z", "a/y"));
    }

    #[test]
    fn mixed() {
        assert!(matches_str("**/[a-z]*.txt", "x/y/foo.txt"));
        assert!(matches_str("images/*.png", "images/a.png"));
    }

    #[test]
    fn escape() {
        assert!(matches_str("\\*", "*"));
        assert!(!matches_str("\\*", "x"));
        assert!(matches_str("\\?", "?"));
        assert!(!matches_str("\\?", "x"));
        assert!(matches_str("\\\\", "\\"));
        assert!(matches_str("a\\?b", "a?b"));
        assert!(!matches_str("a\\?b", "axb"));
        assert!(matches_str("\\[abc]", "[abc]"));
        assert!(matches_str("src/\\*.rs", "src/*.rs"));
        assert!(!matches_str("src/\\*.rs", "src/lib.rs"));
    }

    #[test]
    fn compiled_pattern_reuse() {
        let p = Pattern::compile_str("build/**/*.o");
        assert!(p.matches_str("build/obj/foo.o"));
        assert!(p.matches_str("build/foo.o"));
        assert!(!p.matches_str("build/foo.c"));
    }

    #[test]
    fn deep_pattern_does_not_overflow_stack() {
        // A pattern of many `a?` literals would recurse once per character;
        // without the depth guard this overflows the stack. It should now
        // terminate (returning `false` past the depth cap) without panicking.
        extern crate alloc;
        use alloc::string::String;
        let pat: String = "a?".repeat(5000) + "a";
        let txt: String = "a".repeat(5001);
        let _ = matches_str(&pat, &txt); // must not panic / overflow
    }
}

#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    extern crate std;
    use std::{format, string::String};

    proptest! {
        /// A literal (wildcard-free) pattern always matches exactly that
        /// text, and never matches a strictly longer text.
        #[test]
        fn literal_roundtrip(s in "[a-zA-Z0-9_./]{0,32}") {
            prop_assert!(matches_str(&s, &s));
            let longer: String = format!("{s}x");
            prop_assert!(!matches_str(&s, &longer));
        }

        /// `*.*` matches any non-empty text containing at least one `.`
        /// (and no `/`, since `*` never crosses a segment boundary).
        #[test]
        fn star_dot_star(s in "[a-zA-Z0-9_.]{0,32}") {
            let got = matches_str("*.*", &s);
            let want = s.contains('.') && !s.is_empty();
            prop_assert_eq!(got, want);
        }

        /// `**` matches every possible text (it spans all segments).
        #[test]
        fn starstar_matches_all(s in "[a-zA-Z0-9_./]{0,32}") {
            prop_assert!(matches_str("**", &s));
        }

        /// `[a-z]` matches any single lowercase ASCII letter and rejects
        /// anything else.
        #[test]
        fn class_lower(b in any::<u8>()) {
            let s = [b];
            let text = core::str::from_utf8(&s);
            if let Ok(text) = text {
                let got = matches_str("[a-z]", text);
                let want = b.is_ascii_lowercase();
                prop_assert_eq!(got, want);
            }
        }
    }
}
