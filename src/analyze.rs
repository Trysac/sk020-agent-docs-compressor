//! `adc analyze`: R01 duplicates, R02 near duplicates, R03 long sections, R04 filler.
use crate::md;
use crate::report::{clip, Finding};
use std::collections::HashMap;

pub struct Analysis {
    pub tokens: usize,
    pub inventory: Vec<md::Instr>,
    pub findings: Vec<Finding>,
}

pub fn long_sections(ls: &[md::Line]) -> Vec<md::Section> {
    let mut out: Vec<md::Section> = Vec::new();
    for s in md::sections(ls) {
        if s.level < 2 || s.body_lines() <= 40 {
            continue;
        }
        // keep only the outermost long section
        if out.iter().any(|o| s.start > o.start && s.end <= o.end) {
            continue;
        }
        out.push(s);
    }
    out
}

pub fn analyze(text: &str) -> Analysis {
    let ls = md::lines(text);
    let sents = md::sentences(&ls);
    let inventory = md::instructions(&ls);
    let mut findings: Vec<Finding> = Vec::new();

    // R01 exact duplicates and R02 near duplicates among instructions
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut kept: Vec<&md::Instr> = Vec::new();
    for ins in &inventory {
        let key = md::normalize(&ins.text);
        if md::word_count(&ins.text) < 3 {
            continue;
        }
        if let Some(first) = seen.get(&key) {
            findings.push(Finding {
                rule: "SK020-R01",
                sev: "medium",
                line: ins.line,
                excerpt: clip(&ins.text, 90),
                fix: format!(
                    "merge with the same instruction at line {} and delete this copy",
                    first
                ),
            });
            continue;
        }
        let mut near: Option<&md::Instr> = None;
        if md::word_count(&ins.text) >= 5 {
            for k in &kept {
                if md::similarity(&k.text, &ins.text) >= 0.8 {
                    near = Some(k);
                    break;
                }
            }
        }
        if let Some(k) = near {
            findings.push(Finding {
                rule: "SK020-R02",
                sev: "low",
                line: ins.line,
                excerpt: clip(&ins.text, 90),
                fix: format!(
                    "near duplicate of line {}; keep one wording and merge",
                    k.line
                ),
            });
        }
        seen.insert(key, ins.line);
        kept.push(ins);
    }

    // R03 long sections
    for s in long_sections(&ls) {
        findings.push(Finding {
            rule: "SK020-R03",
            sev: "medium",
            line: s.start,
            excerpt: format!(
                "section \"{}\" has {} lines",
                clip(&s.title, 50),
                s.body_lines()
            ),
            fix: format!(
                "move to references/{}.md and link it from the main file (adc split)",
                md::slug(&s.title)
            ),
        });
    }

    // R04 filler
    for s in &sents {
        if md::is_filler(&s.text) {
            findings.push(Finding {
                rule: "SK020-R04",
                sev: "low",
                line: s.line,
                excerpt: clip(&s.text, 90),
                fix: "delete it; it carries no instruction".to_string(),
            });
        }
    }
    findings.sort_by(|a, b| (a.line, a.rule).cmp(&(b.line, b.rule)));
    Analysis {
        tokens: md::tokens(text.len()),
        inventory,
        findings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(a: &Analysis) -> Vec<&'static str> {
        a.findings.iter().map(|f| f.rule).collect()
    }

    #[test]
    fn exact_duplicate_is_r01() {
        let a = analyze("# T\n\nAlways run the tests before commit.\n\nUse tabs.\n\nAlways run the tests before commit.\n");
        assert_eq!(rules(&a), vec!["SK020-R01"]);
        assert_eq!(a.findings[0].line, 7);
        assert!(a.findings[0].fix.contains("line 3"));
    }

    #[test]
    fn near_duplicate_is_r02() {
        let a = analyze("Always run the full test suite before you commit any change to main.\nAlways run the full test suite before you commit any changes to main.\n");
        assert_eq!(rules(&a), vec!["SK020-R02"]);
    }

    #[test]
    fn long_section_is_r03() {
        let mut t = String::from("# T\n\n## Big\n");
        for i in 0..45 {
            t.push_str(&format!("Item {} here.\n", i));
        }
        t.push_str("\n## Small\nUse tabs.\n");
        let a = analyze(&t);
        assert_eq!(rules(&a), vec!["SK020-R03"]);
        assert!(a.findings[0].fix.contains("references/big.md"));
    }

    #[test]
    fn filler_is_r04_but_instruction_is_not() {
        let a =
            analyze("Welcome to the project!\nHappy coding.\nUse the layout in this document.\n");
        assert_eq!(rules(&a), vec!["SK020-R04", "SK020-R04"]);
    }

    #[test]
    fn compact_file_has_no_findings() {
        let a =
            analyze("# Rules\n\n- Use tabs.\n- Run tests before commit.\n- Never push to main.\n");
        assert!(a.findings.is_empty());
        assert_eq!(a.inventory.len(), 3);
        assert_eq!(a.inventory[0].id, "I001");
    }
}
