# gmac branch

`gmac` is upstream `agnogad/ohmyrust` main plus our commits. Agents load `skills/ohmyrust` through `~/.agents/skills/ohmyrust` from the checkout at `~/op/ohmyrust`, which stays on `gmac`.

## Update

`ua` task `🦀 ohmyrust` fetches upstream and fails when upstream has new commits, listing them and the files a rebase would conflict on. The `/ua` skill then:

1. Rebases: `git -C ~/op/ohmyrust rebase upstream/main`.
2. Resolves each conflict by the rules below and continues the rebase.
3. Judges every new upstream rule, script or reference: **adopt** when it fits gmac, **adapt** when it fits after a change, **drop** when it contradicts gmac. One line per decision in the body of a `chore(gmac): sync upstream <short sha>` commit.
4. Runs `GMAC_CARGO_ROUTE=rustup cargo test` (the cargo fork ignores `CARGO_TARGET_DIR`, which the timings tests set; the upstream CLI is a pure-Rust crate with no dependencies since v0.2.0; its tests pass) and the audit on one gmac crate: `cargo run -q --release --manifest-path ~/op/ohmyrust/Cargo.toml -- audit --cwd ~/op/gmac/agents/tools/gpui-shots --exclude target --json`.
5. Pushes: `git -C ~/op/ohmyrust push --force-with-lease origin gmac`.

## Conflict rules

Global AGENTS.md wins. Concretely:

- Build cache and `./target`: we use the huacnlee cargo fork through the shim and `prune-build-dirs`. Drop `kache`, `cargo-steward`, `cargo-gc` and `sccache` advice; `references/build-and-cache.md` stays deleted, also in `src/assets.rs` (the `include_str!` and the `SKILL_BUNDLE` entry) and in `tests/integration.rs` (`required` list); a rebase that brings them back fails to compile.
- GUI: GPUI with GPUI Kit, never `rune`.
- TLS: `rustls` with `aws-lc-rs`; `ring` stays banned in `assets/deny.toml`.
- Helper scripts run with `bun`. Upstream's CLI is Rust since v0.2.0 (`src/`, `tests/`): run it through plain `cargo run` from the checkout, never install it over `skills/ohmyrust`. Leave the CLI source (`clean`, `doctor`, `new rune-gui`) as upstream has it to keep rebases clean; `SKILL.md` documents only the commands we use (`audit`, `waive`).
- `skills/ohmyrust/SKILL.md` is ours: merge new upstream rules into its Engineering floor instead of taking upstream's file.
- Lint and clippy settings: take upstream's additions unless they conflict with a rule above.
- `LARGE_FILE_LOC` is `Severity::Error` in `src/audit.rs` and `src/audit_cargo.rs`: a gmac rule is an error or absent, never a warning. Keep this patch until upstream makes the severity configurable.
- `lints/` is ours: the dylint library `gmac_lints` (lint `large_file`, the 800-line cap as a compiler error). Upstream has no such folder, so a rebase never conflicts there; the root `Cargo.toml` stays untouched.
