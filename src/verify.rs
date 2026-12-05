//! `adc verify`: every instruction and code block of the original must survive.
use crate::md;
use crate::report::{clip, Finding};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Verification {
    pub instructions: usize,
    pub preserved: usize,
    pub moved: usize,
    pub lost: usize,
    pub code_blocks: usize,
    pub code_altered: usize,
    pub tokens_before: usize,
    pub tokens_after: usize,
    pub findings: Vec<Finding>,
}

fn has(norm_text: &str, sents: &[String], target: &str) -> bool {
    let n = md::normalize(target);
    if n.is_empty() || norm_text.contains(&n) {
        return true;
    }
    md::word_count(target) >= 3 && sents.iter().any(|s| md::similarity(s, target) >= 0.8)
}

fn sentence_texts(text: &str) -> Vec<String> {
    md::sentences(&md::lines(text))
        .into_iter()
        .map(|s| s.text)
        .collect()
}

pub fn verify(orig: &str, new: &str, refs: &[String]) -> Verification {
    let ols = md::lines(orig);
    let inv = md::instructions(&ols);
    let new_norm = md::normalize(new);
    let new_sents = sentence_texts(new);
    let refs_all = refs.join("\n");
    let refs_norm = md::normalize(&refs_all);
    let refs_sents = sentence_texts(&refs_all);
    let mut findings = Vec::new();
    let (mut preserved, mut moved, mut lost) = (0, 0, 0);
    for ins in &inv {
        if has(&new_norm, &new_sents, &ins.text) {
            preserved += 1;
        } else if has(&refs_norm, &refs_sents, &ins.text) {
            moved += 1;
        } else {
            lost += 1;
            findings.push(Finding {
                rule: "SK020-R06",
                sev: "high",
                line: ins.line,
                excerpt: format!("{} {}", ins.id, clip(&ins.text, 90)),
                fix: "restore the instruction in the new file or in a references file".to_string(),
            });
        }
    }
    let blocks = md::code_blocks(orig);
    let mut have: Vec<String> = md::code_blocks(new).into_iter().map(|b| b.1).collect();
    for r in refs {
        have.extend(md::code_blocks(r).into_iter().map(|b| b.1));
    }
    let mut altered = 0;
    for (line, body) in &blocks {
        if !have.iter().any(|h| h == body) {
            altered += 1;
            findings.push(Finding {
                rule: "SK020-R05",
                sev: "high",
                line: *line,
                excerpt: format!(
                    "code block changed or missing: {}",
                    clip(body.lines().next().unwrap_or(""), 70)
                ),
                fix: "copy the block back byte for byte".to_string(),
            });
        }
    }
    findings.sort_by(|a, b| (a.line, a.rule).cmp(&(b.line, b.rule)));
    Verification {
        instructions: inv.len(),
        preserved,
        moved,
        lost,
        code_blocks: blocks.len(),
        code_altered: altered,
        tokens_before: md::tokens(orig.len()),
        tokens_after: md::tokens(new.len()),
        findings,
    }
}

/// Markdown links to local files in `new` that do not exist, checked next to `new` and in `refs_dir`.
pub fn broken_links(new: &str, new_path: &Path, refs_dir: Option<&Path>) -> Vec<String> {
    let base = new_path.parent().unwrap_or(Path::new("."));
    let mut bad = Vec::new();
    let ls = md::lines(new);
    for l in ls.iter().filter(|l| !l.code) {
        let mut rest = l.text.as_str();
        while let Some(i) = rest.find("](") {
            let tail = &rest[i + 2..];
            let end = match tail.find(')') {
                Some(e) => e,
                None => break,
            };
            let target = tail[..end]
                .split('#')
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            rest = &tail[end..];
            if target.is_empty()
                || target.contains("://")
                || target.starts_with("mailto:")
                || target.starts_with('/')
            {
                continue;
            }
            let direct: PathBuf = base.join(&target);
            let via_refs = refs_dir.and_then(|d| Path::new(&target).file_name().map(|n| d.join(n)));
            let ok = direct.exists() || via_refs.map(|p| p.exists()).unwrap_or(false);
            if !ok {
                bad.push(format!(
                    "{}:{}: broken link {}",
                    new_path.display(),
                    l.no,
                    target
                ));
            }
        }
    }
    bad
}

pub fn read_refs(dir: &Path) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    walk(dir, &mut files)?;
    files.sort();
    let mut out = Vec::new();
    for f in files {
        out.push(
            fs::read_to_string(&f).map_err(|e| format!("cannot read {}: {}", f.display(), e))?,
        );
    }
    Ok(out)
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let rd = fs::read_dir(dir).map_err(|e| format!("cannot read {}: {}", dir.display(), e))?;
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out)?;
        } else if p.extension().map(|x| x == "md").unwrap_or(false) {
            out.push(p);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIG: &str = "# T\n\nAlways run the tests before commit.\nNever push to main.\n\n```sh\nmake test\n```\n";

    #[test]
    fn identical_is_clean() {
        let v = verify(ORIG, ORIG, &[]);
        assert_eq!(
            (v.instructions, v.preserved, v.lost, v.code_altered),
            (2, 2, 0, 0)
        );
    }

    #[test]
    fn deleted_instruction_is_r06() {
        let v = verify(
            ORIG,
            "# T\n\nAlways run the tests before commit.\n\n```sh\nmake test\n```\n",
            &[],
        );
        assert_eq!(v.lost, 1);
        assert_eq!(v.findings[0].rule, "SK020-R06");
        assert!(v.findings[0].excerpt.contains("I002"));
    }

    #[test]
    fn moved_to_refs_counts_as_moved() {
        let v = verify(
            ORIG,
            "# T\n\nAlways run the tests before commit.\n\n```sh\nmake test\n```\n",
            &["Never push to main.\n".to_string()],
        );
        assert_eq!((v.preserved, v.moved, v.lost), (1, 1, 0));
    }

    #[test]
    fn altered_code_is_r05() {
        let v = verify(ORIG, "# T\n\nAlways run the tests before commit.\nNever push to main.\n\n```sh\nmake test-all\n```\n", &[]);
        assert_eq!(v.code_altered, 1);
        assert_eq!(v.findings[0].rule, "SK020-R05");
    }

    #[test]
    fn merged_duplicate_is_preserved() {
        let orig = "Use tabs for indentation.\nRun lint.\nUse tabs for indentation.\n";
        let v = verify(orig, "Use tabs for indentation.\nRun lint.\n", &[]);
        assert_eq!(v.lost, 0);
    }
}
