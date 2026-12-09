# Project Blueprints & Starter Templates

Use these minimal, idiomatic baselines when bootstrapping a new Rust project.

## 1. CLI Application (`clap` + `anyhow` + `tracing`)

```toml
[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

- Keep `main()` thin: parse CLI args, initialize `tracing_subscriber`, call `run(args)` returning `anyhow::Result<()>`.

## 2. Library Crate (`thiserror` + minimal features)

```toml
[dependencies]
thiserror = "2"
```

- Expose a single `Error` enum with `#[derive(Debug, thiserror::Error)]`.
- Avoid `features = ["full"]` on `tokio` or `serde` in library crates—enable only what the library uses.

## 3. Async HTTP Service (`axum` + `tokio` + `tracing`)

```toml
[dependencies]
axum = "0.8"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
tokio = { version = "1", features = ["macros", "rt-multi-thread", "signal"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

- Offload CPU/blocking IO with `tokio::task::spawn_blocking`.
- Never hold `std::sync::MutexGuard` across `.await`.

## 4. Workspace Monorepo (`[workspace.dependencies]` + `[workspace.lints]`)

```toml
[workspace]
resolver = "2"
members = ["crates/*"]

[workspace.dependencies]
thiserror = "2"
serde = { version = "1", features = ["derive"] }

[workspace.lints.clippy]
unwrap_used = "deny"
await_holding_lock = "deny"
```

- In each member `Cargo.toml`, add `[lints] workspace = true`.
- If the workspace grows past ~4 crates, add `cargo-hakari` to unify dependency features.

## 5. Desktop GUI

Use GPUI with GPUI Kit, pinned to the exact versions of the other apps in `~/op` (see gtop). Verify screens with `gpui-shots`.

## 6. Repository tooling (`cargo xtask`)

Build, package, sign, release, check and benchmark commands of a Rust repository live in an `xtask` workspace member, not in `.sh`, `.py` or `.ts` files:

```toml
# .cargo/config.toml
[alias]
xtask = "run --package xtask --"
```

```toml
# xtask/Cargo.toml
[package]
name = "xtask"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive"] }
xshell = "0.2"
```

- One `clap` subcommand per task (`cargo xtask package`, `cargo xtask release-notes`); run external tools through `xshell::cmd!`, which quotes each argument.
- Keep the logic in functions with unit tests, so `cargo test --workspace` covers the tooling.
- Use another language only where the host requires it: framework UI code (NSH TSX, Tinycast), fixtures for another language, code inside a container or firmware toolchain, Blender or CAD scripts.
