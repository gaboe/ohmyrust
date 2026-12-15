#![feature(rustc_private)]
#![warn(unused_extern_crates)]

extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_span;

use std::collections::HashSet;
use std::path::Path;

use rustc_errors::{Diag, DiagCtxtHandle, Diagnostic, Level};
use rustc_hir::Mod;
use rustc_hir::def_id::LocalModId;
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_span::{BytePos, FileName, RemapPathScopeComponents};

/// The ceiling of the audit rule `LARGE_FILE_LOC` of ohmyrust.
const MAX_LINES: usize = 800;

dylint_linting::impl_late_lint! {
    /// ### What it does
    ///
    /// Fails a production `.rs` file with more than 800 lines. Files under `tests/`, `benches/`
    /// and `examples/`, `tests.rs`, `*_test.rs`, `*_tests.rs` and `build.rs` are skipped.
    ///
    /// ### Why is this bad?
    ///
    /// A file that large mixes concerns; agents and reviewers read it whole.
    ///
    /// ### Example
    ///
    /// Split it into modules by what belongs together. To keep it for now, put this at the top of
    /// the file:
    ///
    /// ```rust,ignore
    /// #![cfg_attr(dylint_lib = "gmac_lints", allow(large_file, reason = "<why>"))]
    /// ```
    pub LARGE_FILE,
    Deny,
    "a production file with more than 800 lines",
    LargeFile::default()
}

/// Files that a module of this crate already reported on, so an inline `mod x { }` adds nothing.
#[derive(Default)]
struct LargeFile {
    seen: HashSet<String>,
}

impl<'tcx> LateLintPass<'tcx> for LargeFile {
    // One call per module. The module of a file carries that file's inner attributes, so an
    // `allow` at the top of the file reaches the lint emitted here.
    fn check_mod(&mut self, cx: &LateContext<'tcx>, module: &'tcx Mod<'tcx>, _: LocalModId) {
        let source_map = cx.tcx.sess.source_map();
        let file = source_map.lookup_source_file(module.spans.inner_span.lo());
        let FileName::Real(real) = &file.name else {
            return;
        };
        let path = real
            .path(RemapPathScopeComponents::DIAGNOSTICS)
            .to_string_lossy()
            .replace('\\', "/");
        if !self.seen.insert(path.clone()) || !is_production(&relative(&path)) {
            return;
        }
        let Some(src) = file.src.as_deref() else {
            return;
        };
        let lines = src.lines().count();
        if lines > MAX_LINES {
            // The first line of the file, so the report shows where the file starts.
            let first = src.lines().next().map_or(1, str::len).max(1);
            let first = u32::try_from(first).unwrap_or(1);
            let start = module
                .spans
                .inner_span
                .with_lo(file.start_pos)
                .with_hi(file.start_pos + BytePos(first));
            cx.opt_span_lint(LARGE_FILE, Some(start), TooLong { lines });
        }
    }
}

/// The report of one file: its line count against `MAX_LINES`.
struct TooLong {
    lines: usize,
}

impl<'a> Diagnostic<'a> for TooLong {
    fn into_diag(self, dcx: DiagCtxtHandle<'a>, level: Level) -> Diag<'a> {
        Diag::new(
            dcx,
            level,
            format!(
                "file has {} lines (limit {MAX_LINES}); split it into modules by what belongs together",
                self.lines
            ),
        )
    }
}

/// The path below the package root, so a checkout under a folder named `tests` stays in scope.
fn relative(path: &str) -> String {
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let root = root.replace('\\', "/");
    Path::new(path)
        .strip_prefix(&root)
        .map_or_else(|_| path.to_owned(), |rest| rest.to_string_lossy().into_owned())
}

/// Same scope as the audit: no `tests/`, `benches/`, `examples/`, test files or build script.
fn is_production(rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let in_dir = |dir: &str| rel.split('/').any(|part| part == dir);
    !(in_dir("tests")
        || in_dir("benches")
        || in_dir("examples")
        || name == "build.rs"
        || name == "tests.rs"
        || name.ends_with("_test.rs")
        || name.ends_with("_tests.rs"))
}

#[test]
fn ui() {
    dylint_testing::ui_test(env!("CARGO_CRATE_NAME"), "ui");
}
