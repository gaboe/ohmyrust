# Battle-Tested Rust Crate Stack

Prefer well-maintained, idiomatic crates over hand-rolling utilities or pulling abandoned libraries.

| Domain | Recommended Crate(s) | Notes |
| :--- | :--- | :--- |
| **Error Handling (Libs)** | `thiserror` | Typed, structured enums implementing `std::error::Error` |
| **Error Handling (Apps/CLIs)** | `anyhow` (or `eyre`) | Ergonomic context-rich error propagation |
| **CLI Parsing** | `clap` (with `derive` feature) | Standard declarative argument parser |
| **Async Runtime** | `tokio` | Industry default for network/IO services |
| **Logging & Diagnostics** | `tracing` + `tracing-subscriber` | Structured spans & events (sync + async) |
| **Serialization** | `serde` + `serde_json` / `toml` | Zero-boilerplate derive serialization |
| **HTTP Server** | `axum` | Ergonomic, Tower-native, tokio-backed |
| **HTTP Client** | `reqwest` or `ureq` on `rustls` with `aws-lc-rs` | gmac: never `ring`; enable post-quantum key exchange |
| **Hashing / Checksums** | `blake3` | Ultra-fast cryptographic hashing |
| **Data Parallelism** | `rayon` | Drop-in parallel iterators for CPU-bound work |
| **Testing** | `cargo-nextest`, `proptest`, `insta` | Isolated runner, property tests, snapshot tests |
| **System / Process** | `camino` (UTF-8 paths), `tempfile` | Avoid `PathBuf` UTF-8 surprises when paths are text |
| **Native GPU GUI** | GPUI with [GPUI Kit](https://gpui-kit.com/) (`gpui-component`, `gpui-base`, `gpui-kit-assets`) | gmac: pin exact versions matching gtop |

