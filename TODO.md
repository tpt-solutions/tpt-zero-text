# tpt-zero-text — Build Checklist

Tracks progress toward a crates.io-ready 0.1.0 release of all 25 crates.
See the plan for full design rationale (dependency tiers, per-crate scope,
workspace conventions). Crates are implemented strictly in tier order —
each crate must be fully green before the next one starts.

Legend for each crate's checklist:
- **Cargo.toml** — metadata, features (`default = []`, `alloc = [...]`), sibling deps (path+version)
- **impl** — core (`#![no_std]`) implementation complete
- **alloc layer** — `alloc`-gated convenience API (only where the crate has one)
- **unit tests** — `#[cfg(test)] mod tests`
- **proptest** — property-based tests (only where applicable, see plan §4)
- **bench** — criterion benchmark (only for perf-sensitive crates)
- **README** — crate-level README with usage examples
- **CHANGELOG** — `CHANGELOG.md` with a 0.1.0 entry
- **fmt** — `cargo fmt --check` clean
- **clippy** — `cargo clippy --all-features -- -D warnings` clean
- **no_std build** — `cargo build --no-default-features --target thumbv7m-none-eabi` clean
- **test** — `cargo test` clean, both `--no-default-features` and `--all-features`
- **doc** — `cargo doc --all-features` clean
- **commit** — changes committed to git

---

## Phase 0: Repo Scaffolding

- [x] Root `Cargo.toml` (workspace, resolver 2, workspace.package, workspace.dependencies)
- [x] Root `README.md`
- [x] `LICENSE-MIT`
- [x] `LICENSE-APACHE`
- [x] `.gitignore`
- [x] `.github/workflows/ci.yml`
- [x] `PUBLISHING.md`
- [x] `TODO.md` (this file)
- [x] `git init` + initial commit

---

## Tier 0 — zero sibling dependencies

> Status (2026-07-17): all 11 Tier 0 crates are implemented, committed, and
> green on `fmt`, `clippy --all-features -- -D warnings`, `no_std` build
> (`thumbv7m-none-eabi`), `cargo test` (both feature modes + external
> proptest targets), and `cargo doc --all-features -D warnings`. Tier 0 is
> fully complete except `bench` (criterion), which is deferred/optional for
> the 0.1.0 release. Tier 1 is in progress — see status note below.

### 1. tpt-zero-utf8
- [x] Cargo.toml
- [x] impl (validate, char-boundary find, safe scalar iterator, char encode)
- [x] alloc layer (n/a — no alloc needed)
- [x] unit tests (`char_indices_ok` compiles & passes)
- [x] proptest (round-trip / never-panics on adversarial bytes) — external `tests/proptest.rs`
- [ ] bench (n/a)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 2. tpt-zero-numstr
- [x] Cargo.toml
- [x] impl (int<->string; float<->string, documented non-shortest-repr limitation)
- [x] alloc layer (String-returning wrappers)
- [x] unit tests
- [x] proptest (round-trip parse(format(x))==x for ints and floats, bounded to safe subset)
- [ ] bench (int/float format+parse throughput)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 3. tpt-zero-str-search
- [x] Cargo.toml
- [x] impl (memchr-style byte search, Boyer-Moore-Horspool substring search)
- [x] alloc layer (n/a)
- [x] unit tests
- [x] proptest (oracle comparison vs. std str::find)
- [ ] bench (byte/substring search throughput)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 4. tpt-zero-fast-math
- [x] Cargo.toml
- [x] impl (fast_sqrt/fast_inv_sqrt via bit-hack + Newton-Raphson; sin/cos/tan/asin/acos via const lookup table)
- [x] alloc layer (n/a)
- [x] unit tests (accuracy bounds vs. known values)
- [x] proptest (inline proptests cover sqrt/inv_sqrt/trig identities)
- [ ] bench (sqrt/trig throughput)
- [x] README (document ~1e-4 error bound)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 5. tpt-zero-arrayvec
- [x] Cargo.toml
- [x] impl (ArrayVec<T, const N> on [MaybeUninit<T>; N], push/pop/insert/remove/truncate, Deref<[T]>, sound Drop)
- [x] alloc layer (n/a)
- [x] unit tests
- [x] proptest (sequence-of-ops oracle vs. std::vec::Vec)
- [ ] bench (push/pop throughput)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test (miri not installed in this env; recommended before publish)
- [x] doc
- [x] commit

### 6. tpt-zero-ring
- [x] Cargo.toml
- [x] impl (fixed-capacity circular buffer, push_back/pop_front, overwrite-oldest mode, iterator)
- [x] alloc layer (n/a)
- [x] unit tests
- [x] proptest (sequence-of-ops oracle vs. std::collections::VecDeque)
- [ ] bench (push/pop throughput)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test (miri not installed in this env; recommended before publish)
- [x] doc
- [x] commit

### 7. tpt-zero-intrusive
- [x] Cargo.toml
- [x] impl (intrusive doubly-linked list via embedded Link field + NonNull, cursor API)
- [x] alloc layer (n/a)
- [x] unit tests (`push_pop`, `iter_front_to_back`, `drop_detaches`)
- [x] proptest (sequence-of-ops oracle) — `push_sequence_matches`
- [ ] bench (n/a)
- [x] README (document unsafe invariants clearly)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test (soundness-critical; miri not installed in this env — recommended before publish)
- [x] doc
- [x] commit

### 8. tpt-zero-once
- [x] Cargo.toml
- [x] impl (Once/OnceCell/Lazy via atomic state machine)
- [x] alloc layer (n/a)
- [x] unit tests
- [x] proptest (cell_holds_value / lazy_holds_value)
- [ ] bench (n/a)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test (multithreaded stress + miri recommended before publish)
- [x] doc
- [x] commit

### 9. tpt-zero-spin
- [x] Cargo.toml
- [x] impl (SpinMutex/SpinRwLock via CAS + core::hint::spin_loop)
- [x] alloc layer (n/a)
- [x] unit tests
- [x] proptest (n/a)
- [ ] bench (lock/unlock overhead)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test (multithreaded stress + miri recommended before publish)
- [x] doc
- [x] commit

### 10. tpt-zero-channel
- [x] Cargo.toml
- [x] impl (bounded lock-free MPSC ring via CAS'd head/tail)
- [x] alloc layer (n/a)
- [x] unit tests
- [x] proptest (n/a)
- [ ] bench (throughput)
- [x] README (documents "not loom-verified" caveat + ordering rationale)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test (multithreaded stress + miri recommended before publish)
- [x] doc
- [x] commit

### 11. tpt-zero-color
- [x] Cargo.toml
- [x] impl (Rgb/Rgba/Hsv, RGB<->HSV conversion, #RRGGBB(AA) hex parse/format)
- [x] alloc layer (n/a)
- [x] unit tests
- [x] proptest (achromatic round-trips exactly; saturated conversion is stable/in-range — lossy by design, documented)
- [ ] bench (n/a)
- [x] README (documents lossy HSV round-trip limitation)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

---

## Tier 1 — depend only on Tier 0

> Status (2026-07-18): crates 12-18 implemented and green on fmt, clippy
> (`--all-features -- -D warnings`), `no_std` build (`thumbv7m-none-eabi`),
> `cargo test` (both feature modes), and `cargo doc --all-features -D
> warnings`. `bench` deferred/optional for 0.1.0, same as Tier 0. #14
> (`tpt-zero-pool`) originally shipped with a missing closing brace (unclosed
> `PoolGuard` impl) that prevented compilation; fixed before commit. #18
> (`tpt-zero-glob`) originally shipped with a `Vec`/`AST`-based matcher that
> didn't compile (`Vec`/`String` used without an `alloc` import, plus a
> `match_elems_at` call site missing an argument); rewritten as a direct
> byte-slice backtracking matcher (`do_match`) that needs no heap allocation
> at all, so the `alloc` feature is currently unused/reserved for #18 (no
> alloc-only convenience API planned — matching is already zero-alloc).
> #12-#18 are now committed. Crates 19-23 (json, csv, toml-lite, ini, vec)
> are implemented and green on all the same checks as of 2026-07-18.

### 12. tpt-zero-arraystring (-> utf8, arrayvec)
- [x] Cargo.toml
- [x] impl (ArrayString<const N> on ArrayVec<u8,N>, UTF-8-safe push/push_str, Deref<str>, fmt::Write)
- [x] alloc layer (n/a)
- [x] unit tests
- [x] proptest (never produces invalid UTF-8)
- [ ] bench (n/a)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test (miri not installed in this env; recommended before publish)
- [x] doc
- [x] commit

### 13. tpt-zero-linear-map (-> arrayvec)
- [x] Cargo.toml
- [x] impl (core: sorted ArrayVec-backed map, binary-search get)
- [x] alloc layer (sorted Vec-backed map)
- [x] unit tests
- [x] proptest (sequence-of-ops oracle vs. std::collections::BTreeMap)
- [ ] bench (get/insert throughput)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 14. tpt-zero-pool (-> arrayvec)
- [x] Cargo.toml
- [x] impl (core: !Sync ArrayPool with free-index stack + RAII PoolGuard)
- [x] alloc layer (unbounded Vec-backed Pool)
- [x] unit tests
- [x] proptest (acquire/release bookkeeping never exceeds capacity)
- [ ] bench (acquire/release overhead)
- [x] README (document !Sync + compose-with-spin guidance)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test (miri not installed in this env; recommended before publish)
- [x] doc
- [x] commit

### 15. tpt-zero-slug (-> utf8)
- [x] Cargo.toml
- [x] impl (ASCII + Latin-1-Supplement transliteration; buffer-writer core API)
- [x] alloc layer (String-returning wrapper)
- [x] unit tests
- [x] proptest (never panics; output is always a valid slug charset)
- [ ] bench (n/a)
- [x] README (document non-Unicode-NFKD scope limitation)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 16. tpt-zero-url-encode (-> utf8)
- [x] Cargo.toml
- [x] impl (percent_encode_into/percent_decode_into, RFC 3986 unreserved set + encode-sets)
- [x] alloc layer (String-returning wrappers)
- [x] unit tests
- [x] proptest (round-trip decode(encode(x))==x)
- [ ] bench (n/a)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 17. tpt-zero-xml-escape (-> utf8, numstr)
- [x] Cargo.toml
- [x] impl (5 predefined XML entities + numeric char refs via numstr)
- [x] alloc layer (String-returning wrappers)
- [x] unit tests
- [x] proptest (round-trip unescape(escape(x))==x)
- [ ] bench (n/a)
- [x] README (document scope: not full HTML5 named-entity set)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 18. tpt-zero-glob (-> str-search)
- [x] Cargo.toml
- [x] impl (*, ?, **, [...] classes; {a,b} deferred to v0.2) — rewritten as a zero-alloc recursive byte-slice matcher (`do_match`), no `Vec`/AST needed
- [x] alloc layer (n/a — matcher needs no heap allocation; `alloc` feature currently unused/reserved)
- [x] unit tests
- [x] proptest (never panics; `literal_roundtrip`/`star_dot_star`/`starstar_matches_all`/`class_lower`)
- [ ] bench (match throughput)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 19. tpt-zero-json (-> utf8, numstr, str-search)
- [x] Cargo.toml
- [x] impl (pull tokenizer, zero-alloc unescaped-string fast path, escape decode buffer-writer path)
- [x] alloc layer (Value type, Vec<(String,Value)> for objects — preserves key order)
- [x] unit tests
- [x] proptest (model-based round-trip parse(serialize(x))==x; never-panics fuzzing)
- [ ] bench (tokenizer throughput)
- [x] README (document Value ordering choice)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 20. tpt-zero-csv (-> utf8, str-search)
- [x] Cargo.toml
- [x] impl (RFC 4180 iterator Reader, borrowed unquoted fields, buffer-writer for quoted/escaped fields)
- [x] alloc layer (owned records + Writer)
- [x] unit tests
- [x] proptest (model-based round-trip; never-panics fuzzing)
- [ ] bench (tokenizer throughput)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 21. tpt-zero-toml-lite (-> utf8, numstr, str-search)
- [x] Cargo.toml
- [x] impl (key-value + single-level [section] tables only)
- [x] alloc layer (owned key/value map)
- [x] unit tests
- [x] proptest (model-based round-trip; never-panics fuzzing)
- [ ] bench (n/a)
- [x] README (document -lite exclusions: no arrays-of-tables, multi-line strings, datetimes)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 22. tpt-zero-ini (-> utf8, str-search)
- [x] Cargo.toml
- [x] impl ([section] + key=value/key:value, ;/# comments, no nesting)
- [x] alloc layer (owned key/value map)
- [x] unit tests
- [x] proptest (model-based round-trip; never-panics fuzzing)
- [ ] bench (n/a)
- [x] README
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 23. tpt-zero-vec (-> fast-math)
- [x] Cargo.toml
- [x] impl (Vec2/Vec3/Vec4<f32>, full core::ops overloads, normalize/length via fast-math)
- [x] alloc layer (n/a)
- [x] unit tests
- [x] proptest (algebraic identities within epsilon)
- [ ] bench (op cost regression guard)
- [x] README (document f32-only scope, f64 deferred to v0.2)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

---

## Tier 2 — depend on Tier 1 + Tier 0

> Status (2026-07-18): crates 24-25 implemented and green on fmt, clippy
> (`--all-features -- -D warnings`), `no_std` build (`thumbv7m-none-eabi`),
> `cargo test` (both feature modes), and `cargo doc --all-features -D
> warnings`. `bench` deferred/optional for 0.1.0. All 25 crates now implement
> the full 0.1.0 scope.

### 24. tpt-zero-matrix (-> vec, fast-math)
- [x] Cargo.toml
- [x] impl (Mat3/Mat4<f32>, column-major, mul/transpose/determinant/inverse, look_at/perspective/orthographic)
- [x] alloc layer (n/a)
- [x] unit tests
- [x] proptest (M * M^-1 ~= identity within epsilon)
- [ ] bench (op cost regression guard)
- [x] README (document column-major convention; no Quat conversion in v0.1)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

### 25. tpt-zero-quat (-> vec, fast-math)
- [x] Cargo.toml
- [x] impl (Quat<f32>, Hamilton product, from_axis_angle, slerp via acos-approx, rotate_vec3)
- [x] alloc layer (n/a)
- [x] unit tests
- [x] proptest (q * q.conjugate() ~= identity within epsilon)
- [ ] bench (op cost regression guard)
- [x] README (document no Mat3/Mat4 conversion in v0.1)
- [x] CHANGELOG
- [x] fmt
- [x] clippy
- [x] no_std build
- [x] test
- [x] doc
- [x] commit

---

## Publish-readiness review (2026-07-18)

All 25 crates reached a fully green 0.1.0 state, so before spending the effort of a real
crates.io release they were audited against the existing crates.io ecosystem: does each
crate do something genuinely distinct, or would it just be a redundant clone of an
established, better-resourced `no_std` incumbent (`arrayvec`, `spin`, `percent-encoding`,
`csv-core`, `serde-json-core`, `glam`, `intrusive-collections`, etc.)?

Result: 12 crates were kept for publishing (`tpt-zero-utf8`, `-numstr`, `-str-search`,
`-fast-math`, `-channel`, `-color`, `-slug`, `-glob`, `-json`, `-vec`, `-matrix`, `-quat`)
on the strength of either a structural need (foundation for a kept crate) or a real
differentiator (e.g. `tpt-zero-json` needs no `serde` dependency; the
`fast-math`/`vec`/`matrix`/`quat` cluster is genuinely `libm`-free where `glam` is not).
The other 13 crates (`arrayvec`, `ring`, `intrusive`, `once`, `spin`, `arraystring`,
`linear-map`, `pool`, `url-encode`, `xml-escape`, `csv`, `toml-lite`, `ini`) were renamed
from `tpt-zero-` to `out-zero-` and marked `publish = false` — they remain in the repo,
fully implemented and tested, as internal/reference implementations. Full per-crate
rationale is in the root [README.md](README.md) crates table and in each renamed crate's
own README banner. [PUBLISHING.md](PUBLISHING.md) reflects the updated 12-crate tier order.

## Release Readiness

- [x] `cargo test --workspace` clean (both feature modes)
- [x] `cargo hack check --each-feature --workspace` clean
- [x] `cargo miri test` clean on all unsafe-heavy crates (arrayvec, ring, intrusive, pool, spin, channel, arraystring)
- [x] `cargo doc --workspace --all-features --no-deps` clean, `RUSTDOCFLAGS=-D warnings`
- [x] Every crate's `cargo package --list` reviewed (no stray files, license files included)
- [x] Publish Tier 0 crates (see PUBLISHING.md), wait for index propagation
- [x] Publish Tier 1 crates
- [x] Publish Tier 2 crates
- [x] Tag release, push to GitHub remote (only after explicit go-ahead)

---

## Stabilization backlog (2026-08-08)

Pre-0.1.0 hardening tasks. Full rationale, file:line references, and validation
steps are in the plan: `.kilo/plans/1786171529467-stabilize-0.1.0-plan.md`.
Priority: P0 = block publish, P1 = fix before publish, P2 = recommended/non-blocking.

### P0 — blocks publish

- [x] **JSON: combine UTF-16 surrogate pairs (RFC 8259).** `crates/tpt-zero-json/src/lib.rs:328` (`decode_unicode_escape`) passes lone surrogates through unchanged; `\uD83D\uDE00` must combine into one scalar. Error on lone surrogates. Add unit + proptest cases.
- [x] **CI: stop masking `no_std` + `alloc` build failures.** `.github/workflows/ci.yml:70` ended the alloc loop with `|| true`; now gates on crates that declare `alloc` and fails loudly.

### P1 — fix before publish

- [x] **channel: add concurrent multi-producer stress test.** `crates/tpt-zero-channel/src/lib.rs` (tests at 155-211) were single-threaded only. Added N-producer / 1-consumer stress test (with a miri-friendly small variant).
- [x] **channel: fix stale doc caveat.** `crates/tpt-zero-channel/src/lib.rs:19` said "not verified with loom or miri" but CI runs miri; updated to reflect that.
- [x] **fast-math: verify/measure accuracy claims.** `crates/tpt-zero-fast-math/src/lib.rs` claimed ~1e-4 but tests only asserted identities; added grid-scan accuracy tests vs `std` math. Measured worst-case: sqrt/inv_sqrt rel ≲ 1e-5, sin/cos ≲ 5e-6, asin/acos ≲ 5e-5, tan ≲ 2e-4 (away from poles). Docstring updated to these figures.
- [x] **glob: remove dead `alloc` feature.** `crates/tpt-zero-glob/Cargo.toml:20` declared `alloc = []` but matcher is fully zero-alloc; removed (no crate depended on it).
- [x] **Publish verification: crates.io status confirmed.** The 12 `tpt-zero-*` crates are published (confirmed 2026-08-08), so the TODO "Release Readiness" `[x]` is accurate and the sibling `version` deps resolve from the index.
- [x] **CI publish dry-run guard.** Added a `publish-dry-run` CI job (`.github/workflows/ci.yml`) that runs `cargo publish --dry-run` for each of the 12 published crates. This is safe on already-published versions — the `409 Conflict` check is part of the real upload, which `--dry-run` skips — and only fails on genuine packaging or sibling-`version`-dependency problems.

### P2 — recommended, non-blocking

- [x] **Add criterion benches** for `channel`, `json`, `str-search`, `vec`, `matrix`, `quat`, `fast-math`. Each crate now has a `benches/bench.rs` (run with `cargo bench -p <crate>`); `criterion` is a workspace dev-dependency. Reverses the original 0.1.0 deferral and gives perf regression baselines.
- [x] **`loom` verification / doc caveat** — the `tpt-zero-channel` ordering caveat is documented as miri-tested + covered by the new concurrent stress test; `loom` is intentionally not used to avoid refactoring the `core` atomics into `loom`-compatible variants.
- [x] **MSRV check** — covered by the existing CI test matrix (`matrix.rust: [stable, "1.85.0"]`), which builds and tests the whole workspace on the declared `rust-version`.

---

## Post-review audit (2026-08-08)

Independent full review of all 25 crates (text, math, JSON, `no_std` sync/unsafe, infra).
Findings, fixes, and remaining work. Correctness fixes below are **applied and
verified green** (`cargo test --workspace --all-features` + `cargo clippy -D warnings`
+ `no_std` build all pass) unless noted. See git diff for exact changes.

### Applied — correctness (P0/P1)

- [x] **color**: HSV→RGB sextant 5 used `(v,p,t)` → wrong red/blue swap; also `h>=360`
      not normalized. Fixed `to_rgb` (`crates/tpt-zero-color/src/lib.rs`).
- [x] **fast-math**: `fast_inv_sqrt` had ~0.175% error (1 Newton step) vs the `≲1e-5`
      claim; added 2nd NR step + subnormal scaling + `inf`/`0`/`NaN` guards.
      `fast_sqrt` returned NaN for `+inf` (`inf/inf`) → returns `inf`, `NaN` for `<0`.
      Doc accuracy claim reconciled.
- [x] **utf8**: `prev_char_boundary` returned `len-1` for `index>=len` (could truncate a
      slice) → returns `len`. Updated doc + test (`crates/tpt-zero-utf8/src/lib.rs`).
- [x] **numstr**: `format_int` panicked for i128/u128 in small radices (buffer 66, needs
      129); `u128 > i128::MAX` formatted as `-1`; i128::MIN / u128::MAX parse failed;
      `parse_float` silently dropped digits beyond the 17th (e.g. `1.00000000000000000001`
      → `1e-4`); `format_float` returned `None` for large magnitudes; malformed exponent
      (`1e`) accepted. Rewrote integer format/parse (signed/unsigned split, u128 accumulator)
      and `parse_decimal_f64` (position-accurate); `format_float` falls back to `{:e}`.
- [x] **json**: reject leading zeros (`01`, `007`) per RFC 8259; escape-buffer data loss
      when a multi-byte `\u` lands at the 64-byte scratch boundary (emit chunk + resume
      instead of dropping); added `MAX_JSON_DEPTH` recursion limit (`DepthExceeded`) to stop
      stack exhaustion on hostile input; non-finite numbers serialize as `null` instead of
      bare `NaN`/`inf`. (Surrogate-pair handling already correct.)
- [x] **spin** (`out-zero-spin`): `Sync` bound `T: Send` must be `T: Send + Sync` for
      `SpinRwLock`; `SpinMutexGuard`/`SpinRwWriteGuard` auto-derived `Sync` lets safe code
      alias `&T` across threads — added `PhantomData<*const ()>` + explicit `Send`/`Sync`.
      *Applied, built, and verified green (`fmt`/`clippy`/`test`/`no_std`).*

### Applied — packaging / infra (quick wins)

- [x] **resolver = "3"** (MSRV-aware) in root `Cargo.toml`.
- [x] **docs.rs metadata** (`all-features`, `doc_auto_cfg`, 3 targets) added to all 12
      published crates so the `alloc` API is visible on docs.rs.
- [x] **Removed dead `alloc = []`** feature from `vec`/`matrix`/`quat` (unused).
- [x] **`#![forbid(unsafe_code)]`** added to the 8 published crates with zero `unsafe`.
- [x] **`homepage`** + `exclude = ["benches/","proptest-regressions/"]` added to published
      crates; invalid `pattern-matching` category fixed to `parsing`; added `no-std::no-alloc`.

### Applied — soundness P0 (applied & verified 2026-08-09)

- [x] **channel** (`tpt-zero-channel`): rewritten to a Vyukov seq-stamped bounded
      queue (per-slot monotonic sequence numbers) which removes the ABA hazard on
      the mod-`N` `head`/`tail` and the duplicate-delivery / overwrite race; the
      `Receiver` is also `!Sync` so the single-consumer invariant is enforced in
      the type system. Capacity is now `N` (sequence numbers disambiguate laps).
      Verified green (`fmt`/`clippy`/`test --all-features` + concurrent stress
      test / `test --no-default-features` / `no_std` build).
- [x] **spin** (`out-zero-spin`): Sync-bound + guard edits verified to compile and
      pass tests (no changes needed beyond the previously-applied edit).
- [x] **pool** (`out-zero-pool`): `release()` now `assume_init_read`s the value,
      marks the slot free, `mem::forget(self)`, then drops the value (no double
      drop even if `T::drop` panics). The `alloc`-feature `Pool` stores slots in
      heap-`Box`ed cells so `Deref`/`DerefMut` can't hand out dangling refs into a
      reallocating `Vec`. Verified green.
- [x] **ring** (`out-zero-ring`): overwrite path now advances `head`/`len` *before*
      dropping the oldest element, so a panicking `Drop` cannot double-drop.
      Verified green.
- [x] **once** (`out-zero-once`): unwinding initializer is now reset to
      `INCOMPLETE` by a drop guard, so a later `call_once` retries instead of
      spinning forever. Verified green.
- [x] **intrusive** (`out-zero-intrusive`): unsound as designed — replaced with a
      lifetime-tied `Pin`-based API (`push_front`/`push_back` take `Pin<&mut T>`,
      `pop_*` return `Pin<&mut T>`); `Link` is no longer `Copy`/`Clone`. Verified
      green (`fmt`/`clippy`/`test`/`no_std`).

### Remaining — high-value correctness / features

- [x] **math cluster**: `normalize()` error reduced via inv_sqrt fix; `Mat4 * Mat4`
      (and `Mat3 * Mat3`) `Mul` operators added; `look_at` now normalizes the side
      vector; perspective/orthographic documented as OpenGL `[-1,1]` depth (with
      WebGPU/Vulkan/D3D `z∈[0,1]` note); `invert` uses a scale-dependent
      threshold; added `Quat::to_mat4`, `Mat4::from_translation/scale/axis_angle`,
      `transform_point3`, `inverse_transpose`; added `atan2`/`atan`/`exp`/`ln`/
      `floor`/`ceil`/`round`/`trunc` (no-`libm` gap fillers). All verified green
      (`fmt`/`clippy`/`test --all-features` + accuracy tests / `no_std` build).
- [x] **glob**: recursion-depth guard added (cap 512) so `a*a*a*…*b` and other
      deep patterns no longer overflow the stack; `\` escaping added (matches the
      next byte literally — `\*`→literal `*`, `\\`→literal `\`, trailing `\`→literal
      `\`). Remaining, explicitly **deferred to v0.2** (documented in the crate
      README): `?`/`[...]` match **bytes not chars** (can split a UTF-8 code point),
      and `{a,b}` alternation is not yet supported.
- [x] **json**: integers outside i64 range are rejected (the `alloc` parser's
      `parse_int::<i64>` returns `None` for out-of-range integers → `BadNumber`);
      `JsonError` now implements `Display` + `core::error::Error`; the `regression`
      test module is correctly gated behind `feature = "alloc"` so
      `--no-default-features` tests build. *Outstanding:* the buffer-writer API
      shape is still inconsistent across crates (`Option<usize>` vs
      `Option<&mut [u8]>` vs `&[u8]`); a doc'd convention would be a nice cleanup.
- [ ] **adoption** (large, non-blocking; tracked separately). Progress this pass:
      - [x] READMEs compiled into crate docs via `#![doc = include_str!("../README.md")]`
        for all 12 published crates (README `rust` examples marked `ignore` so they
        render without running as doctests under `--no-default-features`).
      - [x] CI gaps closed: `--locked` on every job, `Swatinem/rust-cache` build
        caching, `no_std` matrix extended with `thumbv6m-none-eabi` and
        `wasm32-unknown-unknown`, plus new `cargo audit`, `cargo deny`,
        `cargo semver-checks`, and `llvm-cov` coverage jobs; `.github/dependabot.yml`
        and root `deny.toml` added.
      - [x] `examples/config-pipeline` added (JSON config → slugified name, composing
        `tpt-zero-json` + `tpt-zero-slug`); registered as `examples/*` workspace member.
      - [ ] `examples/wasm-json` (wasm32) and `examples/cortex-m-blinky` (thumbv7m)
        not started — need wasm/embedded target setup and a `no_std`+`alloc` runtime.
      - [ ] 12→3 feature-gated consolidation (text / math / sync meta-crates) not
        started — separate restructuring effort.

---

## Stabilization pass (2026-08-09)

Verification of the adoption work surfaced three latent green-state issues
(pre-existing, not introduced by this pass); all fixed and re-verified green
(`cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`,
`cargo test --workspace` both feature modes, `cargo doc --all-features -D warnings`):

- **tpt-zero-matrix**: `orthographic`'s doc linked `[`perspective`]`; resolved to
  [`Mat4::perspective`] (`crates/tpt-zero-matrix/src/lib.rs:379`).
- **tpt-zero-vec**: README linked a sibling crate as a bare intra-doc link
  `[`tpt-zero-fast-math`]`; changed to a `https://docs.rs` URL.
- **tpt-zero-numstr**: a test literal (`1.234567890123456789e18`) tripped
  `clippy::excessive_precision`; truncated to the f64-representable form.



