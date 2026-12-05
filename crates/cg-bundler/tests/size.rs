//! The size CodinGame counts: UTF-16 units (ADR 0037).

#[test]
fn counts_utf16_units() {
    assert_eq!(cg_bundler::cg_size(""), 0);
    assert_eq!(cg_bundler::cg_size("fn main() {}"), 12);
    // One unit for U+4E00 (3 bytes in UTF-8), two for U+1F600 (4 bytes).
    assert_eq!(cg_bundler::cg_size("a\u{4E00}\u{1F600}"), 4);
}

mod report {
    use std::process::Command;

    const BOT: &str = "uttt-bot-random";

    /// The size report of a real bot adds up, and its bundle is the one
    /// without the report, byte for byte.
    #[test]
    fn totals_add_up_and_the_bundle_does_not_change() {
        let plain = cg_bundler::bundle_package(BOT, None, cg_bundler::Options::default()).unwrap();
        let bundled =
            cg_bundler::bundle_package_report(BOT, None, cg_bundler::Options::default()).unwrap();
        assert_eq!(bundled.code, plain);
        let report = bundled.size_report().unwrap();
        assert_eq!(report.total, cg_bundler::cg_size(&plain));
        let items: usize = report.items.iter().map(|e| e.size).sum();
        let other: usize = report.other.iter().map(|(_, n)| n).sum();
        assert_eq!(items + other, report.total);
        assert!(report.items.iter().any(|e| e.module == "cg_core::rng"));
        assert!(report.items.iter().any(|e| e.module == "uttt_bot_random"));
        // Reading the report leaves the bundle as it was.
        assert_eq!(bundled.code, plain);
    }

    /// The binary writes the same bundle with and without `--size-report`.
    #[test]
    fn the_binary_writes_the_same_bundle_with_the_report() {
        let dir = std::env::temp_dir().join(format!("cg-bundler-size-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let run = |name: &str, extra: &[&std::path::Path]| {
            let out = dir.join(name);
            let mut command = Command::new(env!("CARGO_BIN_EXE_cg-bundler"));
            command.args([BOT, "--output"]).arg(&out);
            if let [report] = extra {
                command.arg("--size-report").arg(report);
            }
            let output = command.output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            std::fs::read(&out).unwrap()
        };
        let report = dir.join("report.md");
        let with = run("with.rs", &[report.as_path()]);
        let without = run("without.rs", &[]);
        assert_eq!(with, without);
        let text = std::fs::read_to_string(&report).unwrap();
        assert!(text.contains("## Per module") && text.contains("## Per item"));
        assert!(text.contains("- Limit: 100000"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
