//! `adc split`: write long sections to files and a proposed main file. Never edits the original.
use crate::analyze::long_sections;
use crate::md;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub struct Plan {
    pub files: Vec<(String, String)>,
    pub proposed: String,
}

pub fn plan(text: &str, out_name: &str) -> Plan {
    let ls = md::lines(text);
    let lines: Vec<&str> = text.lines().collect();
    let secs = long_sections(&ls);
    let mut used: HashSet<String> = HashSet::new();
    let mut files = Vec::new();
    let mut proposed = String::new();
    let mut cursor = 1; // next line number to copy
    for s in &secs {
        let mut slug = md::slug(&s.title);
        let mut n = 2;
        while used.contains(&slug) {
            slug = format!("{}-{}", md::slug(&s.title), n);
            n += 1;
        }
        used.insert(slug.clone());
        // copy everything before the section body (heading included)
        for l in &lines[cursor - 1..s.start] {
            proposed.push_str(l);
            proposed.push('\n');
        }
        proposed.push('\n');
        proposed.push_str(&format!(
            "Details: [{}]({}/{}.md)\n",
            s.title, out_name, slug
        ));
        // section file keeps the heading and the body byte for byte
        let mut body = String::new();
        for l in &lines[s.start - 1..s.end] {
            body.push_str(l);
            body.push('\n');
        }
        files.push((format!("{}.md", slug), body));
        cursor = s.end + 1;
        if cursor <= lines.len() && !lines[cursor - 1].trim().is_empty() {
            proposed.push('\n');
        }
    }
    for l in &lines[cursor - 1..] {
        proposed.push_str(l);
        proposed.push('\n');
    }
    Plan { files, proposed }
}

pub fn write(plan: &Plan, out: &Path, main_name: &str) -> Result<Vec<String>, String> {
    fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {}", out.display(), e))?;
    let mut written = Vec::new();
    for (name, body) in &plan.files {
        let p = out.join(name);
        fs::write(&p, body).map_err(|e| format!("cannot write {}: {}", p.display(), e))?;
        written.push(p.to_string_lossy().replace('\\', "/"));
    }
    let p = out.join(format!("_proposed-{}", main_name));
    fs::write(&p, &plan.proposed).map_err(|e| format!("cannot write {}: {}", p.display(), e))?;
    written.push(p.to_string_lossy().replace('\\', "/"));
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn big() -> String {
        let mut t = String::from("# T\n\nUse tabs.\n\n## Big\n");
        for i in 0..45 {
            t.push_str(&format!("Item {}.\n", i));
        }
        t.push_str("\n## Small\nRun lint.\n");
        t
    }

    #[test]
    fn long_section_moves_and_links() {
        let p = plan(&big(), "references");
        assert_eq!(p.files.len(), 1);
        assert_eq!(p.files[0].0, "big.md");
        assert!(p.files[0].1.starts_with("## Big\nItem 0.\n"));
        assert!(p.proposed.contains("Details: [Big](references/big.md)"));
        assert!(p.proposed.contains("## Small\nRun lint.\n"));
        assert!(!p.proposed.contains("Item 10."));
    }

    #[test]
    fn nothing_long_gives_no_files() {
        let p = plan("# T\n\n## A\nUse tabs.\n", "references");
        assert!(p.files.is_empty());
        assert_eq!(p.proposed, "# T\n\n## A\nUse tabs.\n");
    }
}
