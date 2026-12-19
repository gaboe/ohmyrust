---
name: ohmyrust
description: "Rust engineering rules for agents (gmac fork of agnogad/ohmyrust). Use when writing, reviewing or retrofitting Rust code: lints and clippy.toml, unwrap or panic in production, unsafe without SAFETY, bool parameters, async blocking, crate choice, cargo-deny, or porting code to Rust."
---

# ohmyrust (gmac)

This is the gmac branch of [agnogad/ohmyrust](https://github.com/agnogad/ohmyrust). Global AGENTS.md wins over every line here: plain `cargo` is our fork through the shim, Mac tools are Rust crates in `~/op/gmac`, helper scripts are Bun outside a Rust repository and `cargo xtask` inside one (template 6 in `references/project-templates.md`), GUI apps use GPUI with GPUI Kit.

## Engineering floor

Every Rust change you write or review meets this floor:

1. **No production panics.** `.unwrap()`, `.expect()`, `panic!` and `let _ = <fallible I/O>` live only in `#[cfg(test)]` and `tests/`. A library never calls `std::process::exit`; it returns an error, and only `main` picks the exit code. Production code propagates with `?`: `thiserror` enums in libraries, `anyhow` with `.context(...)` in binaries.
2. **Explained escapes.** Every `unsafe` block has a `// SAFETY:` comment naming the invariant it upholds. Every `#[allow(...)]` carries `reason = "..."`. Every `pub unsafe fn` has a `# Safety` section in its doc comment. A waiver (`waive` or `// ohmyrust:allow RULE reason="..."`) states a real reason: the audit flags broad `#[allow]`, trivial waiver reasons and weak `// SAFETY:` comments (its anti-cheat rules).
3. **Enums over bools.** A function takes a two-variant enum where it would take a `bool` (`max-fn-params-bools = 0`).
4. **Ownership first.** Fix a borrow error by restructuring ownership and borrowing (`&str`, `&[T]`); a `.clone()` or `Arc<Mutex<T>>` needs a reason.
5. **A free executor.** In `async fn`: `tokio::fs`, `tokio::time::sleep`, `spawn_blocking` for CPU or blocking work; a `std::sync::MutexGuard` drops before `.await`.
6. **Lean features.** Libraries enable only the features they use; `tokio` `full` belongs in binaries.
7. **Checked casts.** `TryFrom`/`try_into()` where an `as` cast can truncate or flip sign.

8. **Honest verification.** Never report a gate as passed when `ohmyrust audit` scored it below the `--min-score` (or `--min-normalized-score`) you set, or a gmac check (`cargo clippy`, `cargo test`) was skipped or failed.

9. **Small files and functions.** A production `.rs` file has at most 800 lines (audit rule `LARGE_FILE_LOC`, an error in gmac) and a function at most 100 lines (clippy `too_many_lines`, `deny`). Split a larger one into modules by what belongs together.

Details and examples: [references/agent-pitfalls.md](references/agent-pitfalls.md), [references/idiomatic-and-lints.md](references/idiomatic-and-lints.md).

## Retrofitting a repository

Copy [assets/lints.toml](assets/lints.toml) into `[workspace.lints]` (or `[lints]`), [assets/clippy.toml](assets/clippy.toml) next to `Cargo.toml`, and [assets/deny.toml](assets/deny.toml). A lint with existing hits starts as `warn` and moves to `deny` once its crate is clean; when CI runs clippy with `-D warnings`, start it as `allow` instead and add `#![deny(...)]` at the root of each crate you clean. Every Docker build context that runs clippy or `cargo fmt` must copy `clippy.toml` (and `rustfmt.toml`): without it the `allow-*-in-tests` keys are gone and test helpers fail. Run `cargo fmt --all -- --check` after adding `#![allow(..., reason = "...")]` lines, because long ones wrap. For the 800-line cap in the compiler, add `[workspace.metadata.dylint] libraries = [{ git = "https://github.com/gaboe/ohmyrust", branch = "gmac", pattern = "lints/gmac_lints" }]` to the root `Cargo.toml`, install the tools once with `cargo install cargo-dylint dylint-link`, and run `cargo dylint --all` next to clippy (local check and CI; on a Mac with the gmac cargo shim, prefix `GMAC_CARGO_ROUTE=rustup`, because dylint expects its library under `target/`). It denies the lint `large_file`; keep a file that is still too long with `#![cfg_attr(dylint_lib = "gmac_lints", allow(large_file, reason = "..."))]` at its top, and add `unexpected_cfgs = { level = "warn", check-cfg = ['cfg(dylint_lib, values(any()))'] }` to `[workspace.lints.rust]` so clippy accepts that `cfg`. Measure the hits first with the static scan:

```sh
cargo run -q --release --manifest-path ~/op/ohmyrust/Cargo.toml -- audit --cwd <repo> --exclude target --json
```

The CLI is the pure-Rust crate at the root of `~/op/ohmyrust` and always matches the checked-out `gmac` branch. `--list-rules` prints the rules; `--changed` scans only changed files; `--summary` adds a per-rule count; `--min-normalized-score <0-100>` gates on the size-normalized score (finding density per KLOC), which compares repositories of different size. A root `.ohmyrustignore` lists path prefixes the audit skips, one per line. Record a justified exception with `... -- waive <RULE_ID> --reason "..." [--file <path>] [--expires YYYY-MM-DD] --cwd <repo>`; it writes `.ohmyrust/project.json` and adds `.ohmyrust/` to the repository's `.gitignore`, so a waiver stays local to the checkout, and an expired waiver no longer suppresses its finding; `waive --list` prints the recorded waivers and `waive --remove <RULE_ID>` deletes one. `audit --format sarif` prints SARIF for code scanning. `deps --cwd <repo> --json` lists duplicate crate versions in `Cargo.lock` (`--fail-on-duplicates` and `--fail-on-openssl` exit non-zero for CI); `timings --cwd <repo> --json` ranks the slowest crates of a build (`--run` starts `cargo build --timings` through the shim; `--top N` and `--threshold-secs S` filter the list; `--record` appends the run to `.ohmyrust/timings-history.jsonl` and `--trend` compares the recorded runs). Skip `clean` (the cargo fork and `prune-build-dirs` own `./target`) and `new rune-gui` (GUI apps use GPUI with GPUI Kit); `gate` duplicates the repository's own check. Skip `mcp` and `install --mcp` too: the CLI above gives agents the same audit, and `gmac skill-links` installs the skill.

## Crates

Defaults: [references/crate-stack.md](references/crate-stack.md). Porting another language to Rust: [references/porting-to-rust.md](references/porting-to-rust.md).