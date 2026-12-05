//! Findings and output helpers shared by commands.
pub struct Finding {
    pub rule: &'static str,
    pub sev: &'static str,
    pub line: usize,
    pub excerpt: String,
    pub fix: String,
}

pub fn clip(s: &str, n: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let cut: String = s.chars().take(n).collect();
        format!("{}...", cut)
    }
}

pub fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

pub fn findings_json(file: &str, fs: &[Finding]) -> String {
    let items: Vec<String> = fs
        .iter()
        .map(|f| {
            format!(
                "{{\"rule\":\"{}\",\"severity\":\"{}\",\"file\":\"{}\",\"line\":{},\"excerpt\":\"{}\",\"fix\":\"{}\"}}",
                f.rule,
                f.sev,
                esc(file),
                f.line,
                esc(&f.excerpt),
                esc(&f.fix)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

pub fn findings_md(file: &str, fs: &[Finding], none: &str) -> String {
    if fs.is_empty() {
        return format!("{}\n", none);
    }
    let mut o = String::new();
    for f in fs {
        o.push_str(&format!(
            "- {} [{}] {}:{}: {}\n  Fix: {}\n",
            f.rule, f.sev, file, f.line, f.excerpt, f.fix
        ));
    }
    o
}
