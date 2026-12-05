use agent_docs_compressor::analyze;
use agent_docs_compressor::diff;
use agent_docs_compressor::report;
use agent_docs_compressor::report::{esc, findings_json, findings_md};
use agent_docs_compressor::split;
use agent_docs_compressor::verify;
use std::fs;
use std::path::Path;
use std::process::exit;

const VERSION: &str = "1.0.0";
const MAX_FILE: u64 = 2_000_000;

const USAGE: &str = "adc analyze <file> [--format json|md]
adc verify <orig> <new> [--refs dir] [--format json|md]
adc split <file> --out <dir>
adc diff <orig> <new>
adc --version | --help

Finds redundancy in SKILL.md, AGENTS.md and CLAUDE.md and verifies that a rewrite loses no instruction.
Reads and writes only the files you name. Never rewrites the original, never uses the network.
Exit 0 clean, 1 findings or losses, 2 usage or input error.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => exit(code),
        Err(e) => {
            eprintln!("error: {}", e);
            exit(2);
        }
    }
}

struct Opts {
    pos: Vec<String>,
    format: String,
    refs: Option<String>,
    out: Option<String>,
}

fn parse(args: &[String], allowed: &[&str]) -> Result<Opts, String> {
    let mut o = Opts {
        pos: Vec::new(),
        format: "md".to_string(),
        refs: None,
        out: None,
    };
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a.starts_with("--") {
            let (key, inline) = match a.split_once('=') {
                Some((k, v)) => (k.to_string(), Some(v.to_string())),
                None => (a.clone(), None),
            };
            if !allowed.contains(&key.as_str()) {
                return Err(format!("unknown flag {} for this command", key));
            }
            let val = match inline {
                Some(v) => v,
                None => {
                    i += 1;
                    args.get(i)
                        .cloned()
                        .ok_or_else(|| format!("{} needs a value", key))?
                }
            };
            match key.as_str() {
                "--format" => {
                    if val != "json" && val != "md" {
                        return Err("--format must be json or md".to_string());
                    }
                    o.format = val;
                }
                "--refs" => o.refs = Some(val),
                _ => o.out = Some(val),
            }
        } else {
            o.pos.push(a.clone());
        }
        i += 1;
    }
    Ok(o)
}

fn read(path: &str) -> Result<String, String> {
    let p = Path::new(path);
    let meta = fs::metadata(p).map_err(|_| format!("file not found: {}", path))?;
    if !meta.is_file() {
        return Err(format!("not a file: {}", path));
    }
    if meta.len() > MAX_FILE {
        return Err(format!(
            "file too large (over {} bytes): {}",
            MAX_FILE, path
        ));
    }
    fs::read_to_string(p).map_err(|_| format!("cannot read {} as UTF-8 text", path))
}

fn run(args: &[String]) -> Result<i32, String> {
    if args.is_empty() {
        eprintln!("{}", USAGE);
        return Ok(2);
    }
    match args[0].as_str() {
        "--version" | "-V" => {
            println!("adc {}", VERSION);
            Ok(0)
        }
        "--help" | "-h" => {
            println!("{}", USAGE);
            Ok(0)
        }
        "analyze" => cmd_analyze(&args[1..]),
        "verify" => cmd_verify(&args[1..]),
        "split" => cmd_split(&args[1..]),
        "diff" => cmd_diff(&args[1..]),
        other => Err(format!(
            "unknown command '{}'; use analyze, verify, split or diff",
            other
        )),
    }
}

fn cmd_analyze(args: &[String]) -> Result<i32, String> {
    let o = parse(args, &["--format"])?;
    if o.pos.len() != 1 {
        return Err("analyze needs exactly one <file>".to_string());
    }
    let file = &o.pos[0];
    let text = read(file)?;
    let a = analyze::analyze(&text);
    if o.format == "json" {
        let inv: Vec<String> = a
            .inventory
            .iter()
            .map(|i| {
                format!(
                    "{{\"id\":\"{}\",\"line\":{},\"text\":\"{}\"}}",
                    i.id,
                    i.line,
                    esc(&i.text)
                )
            })
            .collect();
        println!(
            "{{\"tool\":\"adc\",\"version\":\"{}\",\"command\":\"analyze\",\"file\":\"{}\",\"tokens\":{},\"instructions\":{},\"findings\":{},\"inventory\":[{}]}}",
            VERSION,
            esc(file),
            a.tokens,
            a.inventory.len(),
            findings_json(file, &a.findings),
            inv.join(",")
        );
    } else {
        println!("# Context file analysis\n");
        println!("File: {}", file);
        println!("Tokens (approx, bytes/4): {}", a.tokens);
        println!("Instructions: {}\n", a.inventory.len());
        println!("## Findings\n");
        print!("{}", findings_md(file, &a.findings, "No findings."));
        println!("\n## Inventory\n");
        for i in &a.inventory {
            println!("- {} line {}: {}", i.id, i.line, report::clip(&i.text, 100));
        }
    }
    Ok(if a.findings.is_empty() { 0 } else { 1 })
}

fn cmd_verify(args: &[String]) -> Result<i32, String> {
    let o = parse(args, &["--format", "--refs"])?;
    if o.pos.len() != 2 {
        return Err("verify needs <orig> <new>".to_string());
    }
    let (orig_p, new_p) = (&o.pos[0], &o.pos[1]);
    let orig = read(orig_p)?;
    let new = read(new_p)?;
    let (refs, refs_dir) = match &o.refs {
        Some(d) => {
            let p = Path::new(d);
            if !p.is_dir() {
                return Err(format!("refs folder not found: {}", d));
            }
            (verify::read_refs(p)?, Some(p))
        }
        None => (Vec::new(), None),
    };
    let bad = verify::broken_links(&new, Path::new(new_p), refs_dir);
    if !bad.is_empty() {
        return Err(bad.join("\n"));
    }
    let v = verify::verify(&orig, &new, &refs);
    let saved = if v.tokens_before == 0 {
        0
    } else {
        (v.tokens_before as i64 - v.tokens_after as i64) * 100 / v.tokens_before as i64
    };
    if o.format == "json" {
        println!(
            "{{\"tool\":\"adc\",\"version\":\"{}\",\"command\":\"verify\",\"original\":\"{}\",\"new\":\"{}\",\"summary\":{{\"instructions\":{},\"preserved\":{},\"moved\":{},\"lost\":{},\"code_blocks\":{},\"code_altered\":{},\"tokens_before\":{},\"tokens_after\":{},\"saved_percent\":{}}},\"findings\":{}}}",
            VERSION,
            esc(orig_p),
            esc(new_p),
            v.instructions,
            v.preserved,
            v.moved,
            v.lost,
            v.code_blocks,
            v.code_altered,
            v.tokens_before,
            v.tokens_after,
            saved,
            findings_json(orig_p, &v.findings)
        );
    } else {
        println!("# Verification\n");
        println!("Original: {} (tokens {})", orig_p, v.tokens_before);
        println!(
            "New: {} (tokens {}, saved {}%)",
            new_p, v.tokens_after, saved
        );
        println!(
            "Instructions: {} preserved: {} moved: {} lost: {}",
            v.instructions, v.preserved, v.moved, v.lost
        );
        println!(
            "Code blocks: {} altered: {}\n",
            v.code_blocks, v.code_altered
        );
        println!("## Findings\n");
        print!("{}", findings_md(orig_p, &v.findings, "No losses."));
    }
    Ok(if v.findings.is_empty() { 0 } else { 1 })
}

fn cmd_split(args: &[String]) -> Result<i32, String> {
    let o = parse(args, &["--out"])?;
    if o.pos.len() != 1 {
        return Err("split needs exactly one <file>".to_string());
    }
    let out = o.out.ok_or_else(|| "split needs --out <dir>".to_string())?;
    let text = read(&o.pos[0])?;
    let out_path = Path::new(&out);
    let out_name = out_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "references".to_string());
    let plan = split::plan(&text, &out_name);
    if plan.files.is_empty() {
        println!("No section over 40 lines; nothing to split.");
        return Ok(0);
    }
    let main_name = Path::new(&o.pos[0])
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "main.md".to_string());
    let written = split::write(&plan, out_path, &main_name)?;
    println!("Wrote {} files; the original is untouched:", written.len());
    for w in written {
        println!("- {}", w);
    }
    println!(
        "Review the proposed file, then run adc verify <orig> <proposed> --refs {}",
        out
    );
    Ok(0)
}

fn cmd_diff(args: &[String]) -> Result<i32, String> {
    let o = parse(args, &[])?;
    if o.pos.len() != 2 {
        return Err("diff needs <orig> <new>".to_string());
    }
    let a = read(&o.pos[0])?;
    let b = read(&o.pos[1])?;
    let d = diff::unified(&o.pos[0], &o.pos[1], &a, &b);
    if d.is_empty() {
        println!("Files are identical.");
    } else {
        print!("{}", d);
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn code(args: &[&str]) -> i32 {
        let owned: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        run(&owned).unwrap_or(2)
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("adc-unit-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn analyze_runs_in_every_format() {
        for fmt in ["md", "json"] {
            for f in ["dup-rule", "near-dup", "long-section", "compact"] {
                let p = format!("testdata/{}.md", f);
                let c = code(&["analyze", &p, "--format", fmt]);
                assert!(c == 0 || c == 1, "{} gave {}", f, c);
            }
        }
        assert_eq!(code(&["analyze", "testdata/compact.md"]), 0);
    }

    #[test]
    fn verify_paths() {
        for fmt in ["md", "json"] {
            assert_eq!(
                code(&[
                    "verify",
                    "testdata/original.md",
                    "testdata/lost-rule.md",
                    "--format",
                    fmt
                ]),
                1
            );
            assert_eq!(
                code(&[
                    "verify",
                    "testdata/original.md",
                    "testdata/code-changed.md",
                    "--format",
                    fmt
                ]),
                1
            );
            assert_eq!(
                code(&[
                    "verify",
                    "testdata/original.md",
                    "testdata/rewrite-good.md",
                    "--refs",
                    "testdata/refs-good",
                    "--format",
                    fmt,
                ]),
                0
            );
        }
        assert_eq!(
            code(&["verify", "testdata/original.md", "testdata/rewrite-good.md"]),
            2
        );
        assert_eq!(
            code(&["verify", "testdata/original.md", "testdata/broken-link.md"]),
            2
        );
    }

    #[test]
    fn split_writes_proposal_and_nothing_for_compact() {
        let out = tmp("split").join("references");
        assert_eq!(
            code(&[
                "split",
                "testdata/long-section.md",
                "--out",
                out.to_str().unwrap()
            ]),
            0
        );
        assert!(out.join("release-notes.md").exists());
        let none = tmp("split-none").join("references");
        assert_eq!(
            code(&[
                "split",
                "testdata/compact.md",
                "--out",
                none.to_str().unwrap()
            ]),
            0
        );
        assert!(!none.exists());
    }

    #[test]
    fn diff_exits_zero() {
        assert_eq!(
            code(&["diff", "testdata/original.md", "testdata/lost-rule.md"]),
            0
        );
    }

    #[test]
    fn bad_usage_exits_two() {
        assert_eq!(code(&[]), 2);
        assert_eq!(code(&["nope"]), 2);
        assert_eq!(code(&["analyze", "testdata/missing.md"]), 2);
        assert_eq!(
            code(&["analyze", "testdata/compact.md", "--format", "xml"]),
            2
        );
        assert_eq!(code(&["verify", "testdata/original.md"]), 2);
        assert_eq!(code(&["split", "testdata/compact.md"]), 2);
    }

    #[test]
    fn version_exits_zero() {
        assert_eq!(code(&["--version"]), 0);
    }
}
