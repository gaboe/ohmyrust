# gmac_lints

Dylint lints of the gmac fork of ohmyrust. A repository loads them from its root `Cargo.toml`:

```toml
[workspace.metadata.dylint]
libraries = [{ git = "https://github.com/gaboe/ohmyrust", branch = "gmac", pattern = "lints/gmac_lints" }]
```

Run them with `cargo dylint --all` (install: `cargo install cargo-dylint dylint-link`).

## large_file

Level `deny`. A production `.rs` file with more than 800 lines fails. Tests (`tests/`, `tests.rs`, `*_test.rs`,
`*_tests.rs`), `benches/`, `examples/` and `build.rs` are out of scope; the count is the same as the audit rule
`LARGE_FILE_LOC` (`str::lines().count()`).

Allow it at the top of one file, with a reason:

```rust
#![cfg_attr(dylint_lib = "gmac_lints", allow(large_file, reason = "split pending; tracked by the 800-line cap"))]
```

The cfg needs `unexpected_cfgs = { level = "warn", check-cfg = ['cfg(dylint_lib, values(any()))'] }` in the repository's
`[lints.rust]` table, or plain clippy warns about it.
