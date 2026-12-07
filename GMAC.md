# gmac branch

`gmac` is upstream `agnogad/ohmyrust` main plus our commits. Agents load `skills/ohmyrust` through `~/.agents/skills/ohmyrust` from the checkout at `~/op/ohmyrust`, which stays on `gmac`.

## Update

`ua` task `🦀 ohmyrust` fetches upstream and fails when upstream has new commits, listing them and the files a rebase would conflict on. The `/ua` skill then:

1. Rebases: `git -C ~/op/ohmyrust rebase upstream/main`.
2. Resolves each conflict by the rules below and continues the rebase.
3. Judges every new upstream rule, script or reference: **adopt** when it fits gmac, **adapt** when it fits after a change, **drop** when it contradicts gmac. One line per decision in the body of a `chore(gmac): sync upstream <short sha>` commit.
4. Runs `node --test test/` (2 tests fail on upstream too while the cargo shim is on PATH) and the audit on one gmac crate.
5. Pushes: `git -C ~/op/ohmyrust push --force-with-lease origin gmac`.

## Conflict rules

Global AGENTS.md wins. Concretely:

- Build cache and `./target`: we use the huacnlee cargo fork through the shim and `prune-build-dirs`. Drop `kache`, `cargo-steward`, `cargo-gc` and `sccache` advice; `references/build-and-cache.md` stays deleted.
- GUI: GPUI with GPUI Kit, never `rune`.
- TLS: `rustls` with `aws-lc-rs`; `ring` stays banned in `assets/deny.toml`.
- Helper scripts run with `bun`; new Node scripts stay usable through `bun`.
- `skills/ohmyrust/SKILL.md` is ours: merge new upstream rules into its Engineering floor instead of taking upstream's file.
- Lint and clippy settings: take upstream's additions unless they conflict with a rule above.
