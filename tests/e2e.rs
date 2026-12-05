use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn run(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_adc"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run binary");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn tmp(name: &str) -> PathBuf {
    let p = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn duplicate_rule_gives_r01_with_merge_fix() {
    let (code, out, _) = run(&["analyze", "testdata/dup-rule.md"]);
    assert_eq!(code, 1);
    assert!(out.contains("SK020-R01"));
    assert!(out.contains("merge with the same instruction"));
    assert!(out.contains("SK020-R04"));
}

#[test]
fn near_duplicate_gives_r02() {
    let (_, out, _) = run(&["analyze", "testdata/near-dup.md"]);
    assert!(out.contains("SK020-R02"));
    assert!(!out.contains("SK020-R01"));
}

#[test]
fn long_section_gives_r03_with_destination() {
    let (code, out, _) = run(&["analyze", "testdata/long-section.md"]);
    assert_eq!(code, 1);
    assert!(out.contains("SK020-R03"));
    assert!(out.contains("references/release-notes.md"));
}

#[test]
fn deleted_rule_gives_r06_exit_1() {
    let (code, out, _) = run(&["verify", "testdata/original.md", "testdata/lost-rule.md"]);
    assert_eq!(code, 1);
    assert!(out.contains("SK020-R06"));
    assert!(out.contains("Never push directly to main"));
}

#[test]
fn changed_code_block_gives_r05() {
    let (code, out, _) = run(&["verify", "testdata/original.md", "testdata/code-changed.md"]);
    assert_eq!(code, 1);
    assert!(out.contains("SK020-R05"));
    assert!(!out.contains("SK020-R06"));
}

#[test]
fn compact_file_is_clean() {
    let (code, out, _) = run(&["analyze", "testdata/compact.md"]);
    assert_eq!(code, 0);
    assert!(out.contains("No findings."));
}

#[test]
fn good_rewrite_with_refs_is_clean_and_counts_moved() {
    let (code, out, _) = run(&[
        "verify",
        "testdata/original.md",
        "testdata/rewrite-good.md",
        "--refs",
        "testdata/refs-good",
        "--format",
        "json",
    ]);
    assert_eq!(code, 0, "{}", out);
    assert!(out.contains("\"lost\":0"));
    assert!(out.contains("\"moved\":2"));
    assert!(out.contains("\"code_altered\":0"));
}

#[test]
fn good_rewrite_without_refs_is_a_broken_link_error() {
    let (code, _, err) = run(&["verify", "testdata/original.md", "testdata/rewrite-good.md"]);
    assert_eq!(code, 2);
    assert!(err.contains("broken link references/review.md"));
}

#[test]
fn broken_link_is_an_error() {
    let (code, _, err) = run(&["verify", "testdata/original.md", "testdata/broken-link.md"]);
    assert_eq!(code, 2);
    assert!(err.contains("broken link references/missing.md"));
}

#[test]
fn split_then_verify_round_trip_leaves_original_untouched() {
    let out_dir = tmp("split-out");
    let before = fs::read("testdata/long-section.md").unwrap();
    let (code, out, _) = run(&[
        "split",
        "testdata/long-section.md",
        "--out",
        out_dir.join("references").to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{}", out);
    assert!(out.contains("original is untouched"));
    assert_eq!(before, fs::read("testdata/long-section.md").unwrap());
    let refs = out_dir.join("references");
    assert!(refs.join("release-notes.md").exists());
    let proposed = refs.join("_proposed-long-section.md");
    let text = fs::read_to_string(&proposed).unwrap();
    assert!(text.contains("Details: [Release notes](references/release-notes.md)"));
    assert!(!text.contains("Release item 30"));
    let (c2, o2, e2) = run(&[
        "verify",
        "testdata/long-section.md",
        proposed.to_str().unwrap(),
        "--refs",
        refs.to_str().unwrap(),
    ]);
    assert_eq!(c2, 0, "{}{}", o2, e2);
    assert!(o2.contains("No losses."));
}

#[test]
fn split_with_nothing_long_writes_nothing() {
    let out_dir = tmp("split-none");
    let (code, out, _) = run(&[
        "split",
        "testdata/compact.md",
        "--out",
        out_dir.join("references").to_str().unwrap(),
    ]);
    assert_eq!(code, 0);
    assert!(out.contains("nothing to split"));
    assert!(!out_dir.join("references").exists());
}

#[test]
fn diff_is_reproducible() {
    let (c1, a, _) = run(&["diff", "testdata/original.md", "testdata/lost-rule.md"]);
    let (_, b, _) = run(&["diff", "testdata/original.md", "testdata/lost-rule.md"]);
    assert_eq!(c1, 0);
    assert!(a.contains("-- Never push directly to main."));
    assert!(a.starts_with("--- testdata/original.md\n+++ testdata/lost-rule.md\n@@"));
    assert_eq!(a, b);
}

#[test]
fn json_output_is_deterministic() {
    for a in [
        vec!["analyze", "testdata/dup-rule.md", "--format", "json"],
        vec![
            "verify",
            "testdata/original.md",
            "testdata/lost-rule.md",
            "--format",
            "json",
        ],
    ] {
        let (_, x, _) = run(&a);
        let (_, y, _) = run(&a);
        assert!(x.contains("\"findings\""));
        assert_eq!(x, y);
    }
}

#[test]
fn bad_usage_exits_two() {
    assert_eq!(run(&[]).0, 2);
    assert_eq!(run(&["nope"]).0, 2);
    assert_eq!(run(&["analyze", "testdata/missing.md"]).0, 2);
    assert_eq!(
        run(&["analyze", "testdata/compact.md", "--format", "xml"]).0,
        2
    );
    assert_eq!(run(&["verify", "testdata/original.md"]).0, 2);
    assert_eq!(run(&["split", "testdata/compact.md"]).0, 2);
}

#[test]
fn version_flag() {
    let (code, out, _) = run(&["--version"]);
    assert_eq!(code, 0);
    assert!(out.contains("1.0.0"));
}
