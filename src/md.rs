//! Markdown helpers: lines, fences, sections, sentences, instructions, similarity.
use std::collections::BTreeSet;

pub struct Line {
    pub no: usize,
    pub text: String,
    pub code: bool,
}

/// Split into lines and mark fenced code (fence lines included).
pub fn lines(text: &str) -> Vec<Line> {
    let mut out = Vec::new();
    let mut fence: Option<char> = None;
    for (i, raw) in text.lines().enumerate() {
        let t = raw.trim_start();
        let marker = if t.starts_with("```") {
            Some('`')
        } else if t.starts_with("~~~") {
            Some('~')
        } else {
            None
        };
        let mut code = fence.is_some();
        match (fence, marker) {
            (None, Some(m)) => {
                fence = Some(m);
                code = true;
            }
            (Some(f), Some(m)) if f == m => {
                fence = None;
                code = true;
            }
            _ => {}
        }
        out.push(Line {
            no: i + 1,
            text: raw.to_string(),
            code,
        });
    }
    out
}

/// Fenced code blocks: (line of the opening fence, content between fences).
pub fn code_blocks(text: &str) -> Vec<(usize, String)> {
    let ls = lines(text);
    let mut out = Vec::new();
    let mut cur: Option<(usize, Vec<&str>)> = None;
    let mut fence: Option<char> = None;
    for l in &ls {
        let t = l.text.trim_start();
        let marker = if t.starts_with("```") {
            Some('`')
        } else if t.starts_with("~~~") {
            Some('~')
        } else {
            None
        };
        match (fence, marker) {
            (None, Some(m)) => {
                fence = Some(m);
                cur = Some((l.no, Vec::new()));
            }
            (Some(f), Some(m)) if f == m => {
                fence = None;
                if let Some((no, body)) = cur.take() {
                    out.push((no, body.join("\n")));
                }
            }
            (Some(_), _) => {
                if let Some((_, body)) = cur.as_mut() {
                    body.push(&l.text);
                }
            }
            _ => {}
        }
    }
    out
}

pub struct Section {
    pub level: usize,
    pub title: String,
    pub start: usize,
    pub end: usize,
}

impl Section {
    pub fn body_lines(&self) -> usize {
        self.end - self.start
    }
}

fn heading(text: &str) -> Option<(usize, String)> {
    let t = text.trim_start();
    let n = t.chars().take_while(|c| *c == '#').count();
    if n == 0 || n > 6 {
        return None;
    }
    let rest = &t[n..];
    if !rest.starts_with(' ') {
        return None;
    }
    Some((n, rest.trim().to_string()))
}

/// Sections with their last non-blank line. `end` is the last line number of the section.
pub fn sections(ls: &[Line]) -> Vec<Section> {
    let heads: Vec<(usize, usize, String)> = ls
        .iter()
        .filter(|l| !l.code)
        .filter_map(|l| heading(&l.text).map(|(lv, t)| (l.no, lv, t)))
        .collect();
    let mut out = Vec::new();
    for (idx, (no, level, title)) in heads.iter().enumerate() {
        let mut end = ls.len();
        for (no2, level2, _) in heads.iter().skip(idx + 1) {
            if level2 <= level {
                end = no2 - 1;
                break;
            }
        }
        while end > *no && ls[end - 1].text.trim().is_empty() {
            end -= 1;
        }
        out.push(Section {
            level: *level,
            title: title.clone(),
            start: *no,
            end,
        });
    }
    out
}

pub fn slug(title: &str) -> String {
    let mut s = String::new();
    for c in title.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    let s = s.trim_end_matches('-').to_string();
    if s.is_empty() {
        "section".to_string()
    } else {
        s
    }
}

pub fn normalize(s: &str) -> String {
    let mut out = String::new();
    let mut space = true;
    for c in s.to_lowercase().chars() {
        if c.is_alphanumeric() {
            out.push(c);
            space = false;
        } else if !space {
            out.push(' ');
            space = true;
        }
    }
    out.trim_end().to_string()
}

pub struct Sentence {
    pub line: usize,
    pub text: String,
}

fn strip_marker(t: &str) -> &str {
    let t = t.trim_start();
    let t = t.strip_prefix("> ").unwrap_or(t);
    for p in ["- [ ] ", "- [x] ", "- ", "* ", "+ "] {
        if let Some(r) = t.strip_prefix(p) {
            return r.trim_start();
        }
    }
    let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 && digits <= 3 {
        let r = &t[digits..];
        if let Some(r) = r.strip_prefix(". ").or_else(|| r.strip_prefix(") ")) {
            return r.trim_start();
        }
    }
    t
}

fn split_sentences(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut tick = false;
    for (i, c) in chars.iter().enumerate() {
        cur.push(*c);
        if *c == '`' {
            tick = !tick;
        }
        if tick || !matches!(c, '.' | '!' | '?' | ';') {
            continue;
        }
        let next_ok = i + 1 >= chars.len() || chars[i + 1] == ' ';
        if !next_ok {
            continue;
        }
        let last = cur
            .trim_end_matches(|x: char| ".!?;".contains(x))
            .rsplit(' ')
            .next()
            .unwrap_or("")
            .to_lowercase();
        if *c == '.' && (last.len() <= 1 || matches!(last.as_str(), "e.g" | "i.e" | "etc" | "vs")) {
            continue;
        }
        out.push(std::mem::take(&mut cur));
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out.into_iter()
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

/// Sentences of prose lines (no code, headings, tables or blank lines).
pub fn sentences(ls: &[Line]) -> Vec<Sentence> {
    let mut out = Vec::new();
    for l in ls {
        let t = l.text.trim();
        if l.code
            || t.is_empty()
            || t.starts_with('#')
            || t.starts_with('|')
            || t.starts_with("---")
            || t.starts_with("<!--")
        {
            continue;
        }
        let body = strip_marker(t).replace("**", "").replace("__", "");
        for s in split_sentences(&body) {
            out.push(Sentence {
                line: l.no,
                text: s,
            });
        }
    }
    out
}

const IMPERATIVES: &[&str] = &[
    "activate",
    "add",
    "always",
    "answer",
    "apply",
    "ask",
    "avoid",
    "be",
    "build",
    "call",
    "check",
    "choose",
    "clean",
    "commit",
    "confirm",
    "create",
    "define",
    "delete",
    "do",
    "document",
    "don't",
    "dont",
    "ensure",
    "explain",
    "finish",
    "fix",
    "follow",
    "format",
    "generate",
    "give",
    "handle",
    "ignore",
    "include",
    "install",
    "keep",
    "limit",
    "list",
    "load",
    "log",
    "make",
    "mark",
    "merge",
    "move",
    "name",
    "never",
    "open",
    "pass",
    "prefer",
    "print",
    "prioritize",
    "provide",
    "push",
    "put",
    "read",
    "record",
    "refactor",
    "reject",
    "remember",
    "remove",
    "rename",
    "replace",
    "reply",
    "report",
    "require",
    "resolve",
    "respond",
    "return",
    "review",
    "run",
    "save",
    "search",
    "select",
    "send",
    "set",
    "show",
    "skip",
    "split",
    "start",
    "stay",
    "stop",
    "store",
    "take",
    "test",
    "treat",
    "trigger",
    "try",
    "update",
    "use",
    "validate",
    "verify",
    "wait",
    "write",
];
const MODALS: &[&str] = &[
    " must ", " should ", " never ", " always ", " do not ", " shall ",
];
const CONDITIONAL: &[&str] = &[
    "if", "when", "before", "after", "once", "unless", "for", "on", "while", "whenever",
];

fn first_word(s: &str) -> String {
    s.split_whitespace()
        .next()
        .unwrap_or("")
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
        .to_lowercase()
}

fn starts_imperative(s: &str) -> bool {
    let mut t = s.trim();
    let low = t.to_lowercase();
    if low.starts_with("please ") {
        t = &t[7..];
    }
    IMPERATIVES.contains(&first_word(t).as_str())
}

pub fn is_instruction(s: &str) -> bool {
    let t = s.trim();
    if t.ends_with('?') || t.split_whitespace().count() < 2 {
        return false;
    }
    if starts_imperative(t) {
        return true;
    }
    let low = format!(" {} ", t.to_lowercase());
    if MODALS.iter().any(|m| low.contains(m)) {
        return true;
    }
    if CONDITIONAL.contains(&first_word(t).as_str()) {
        if let Some(i) = t.find(',') {
            return starts_imperative(&t[i + 1..]);
        }
    }
    false
}

const FILLER: &[&str] = &[
    "welcome to",
    "this document",
    "this file",
    "this guide",
    "thank you",
    "thanks for",
    "hope this",
    "feel free",
    "happy coding",
    "in this section",
    "as you may know",
    "as you know",
    "the following",
    "below you will find",
    "we hope",
    "enjoy",
];

pub fn is_filler(s: &str) -> bool {
    if is_instruction(s) {
        return false;
    }
    let low = s.trim().to_lowercase();
    FILLER.iter().any(|f| low.starts_with(f))
}

pub struct Instr {
    pub id: String,
    pub line: usize,
    pub text: String,
}

pub fn instructions(ls: &[Line]) -> Vec<Instr> {
    let mut out = Vec::new();
    for s in sentences(ls) {
        if is_instruction(&s.text) {
            out.push(Instr {
                id: format!("I{:03}", out.len() + 1),
                line: s.line,
                text: s.text,
            });
        }
    }
    out
}

pub fn tokens(bytes: usize) -> usize {
    bytes.div_ceil(4)
}

fn stem(w: &str) -> &str {
    if w.len() > 3 && w.ends_with('s') {
        &w[..w.len() - 1]
    } else {
        w
    }
}

fn features(s: &str) -> BTreeSet<String> {
    let norm = normalize(s);
    let words: Vec<&str> = norm
        .split(' ')
        .filter(|w| !w.is_empty())
        .map(stem)
        .collect();
    let mut set = BTreeSet::new();
    for w in &words {
        set.insert(w.to_string());
    }
    for p in words.windows(2) {
        set.insert(format!("{} {}", p[0], p[1]));
    }
    set
}

/// Dice coefficient over word unigrams and bigrams (plural s ignored).
pub fn similarity(a: &str, b: &str) -> f64 {
    let (fa, fb) = (features(a), features(b));
    if fa.is_empty() || fb.is_empty() {
        return 0.0;
    }
    let inter = fa.intersection(&fb).count() as f64;
    2.0 * inter / (fa.len() + fb.len()) as f64
}

pub fn word_count(s: &str) -> usize {
    normalize(s).split(' ').filter(|w| !w.is_empty()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fences_mark_code_lines() {
        let ls = lines("a\n```sh\nrun x\n```\nb\n");
        let flags: Vec<bool> = ls.iter().map(|l| l.code).collect();
        assert_eq!(flags, vec![false, true, true, true, false]);
        let blocks = code_blocks("a\n```sh\nrun x\nrun y\n```\n");
        assert_eq!(blocks, vec![(2, "run x\nrun y".to_string())]);
    }

    #[test]
    fn sections_end_at_next_heading() {
        let ls = lines("# T\n\n## A\none\ntwo\n\n## B\nthree\n");
        let s = sections(&ls);
        let a = s.iter().find(|x| x.title == "A").unwrap();
        assert_eq!((a.start, a.end, a.body_lines()), (3, 5, 2));
    }

    #[test]
    fn imperative_detection() {
        assert!(is_instruction("Always run the tests before you commit."));
        assert!(is_instruction("Please use tabs for indentation."));
        assert!(is_instruction(
            "When the build fails, run the linter first."
        ));
        assert!(is_instruction("The agent must not push to main."));
        assert!(!is_instruction("This project is a small web app."));
        assert!(!is_instruction("Welcome to the project!"));
        assert!(!is_instruction("Is this a question?"));
    }

    #[test]
    fn filler_detection() {
        assert!(is_filler("Welcome to the project!"));
        assert!(is_filler("This document explains the layout."));
        assert!(!is_filler("Use the layout from this document."));
    }

    #[test]
    fn sentences_skip_code_and_split() {
        let ls = lines("- Run `a. b` now. Then stop.\n```\nrun hidden\n```\n");
        let s = sentences(&ls);
        let t: Vec<&str> = s.iter().map(|x| x.text.as_str()).collect();
        assert_eq!(t, vec!["Run `a. b` now.", "Then stop."]);
    }

    #[test]
    fn similarity_scores() {
        assert!(
            similarity(
                "Always run the full test suite before you commit any change to main.",
                "Always run the full test suite before you commit any changes to main."
            ) >= 0.8
        );
        assert!(similarity("Use tabs.", "Never push to main.") < 0.3);
    }

    #[test]
    fn slug_and_tokens() {
        assert_eq!(slug("Release & Deploy Notes!"), "release-deploy-notes");
        assert_eq!(tokens(10), 3);
    }
}
