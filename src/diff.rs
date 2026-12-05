//! Unified diff (3 lines of context) built from a longest common subsequence.

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Eq,
    Del,
    Ins,
}

fn script<'a>(a: &[&'a str], b: &[&'a str]) -> Vec<(Op, &'a str)> {
    let (n, m) = (a.len(), b.len());
    let mut t = vec![0u32; (n + 1) * (m + 1)];
    let w = m + 1;
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            t[i * w + j] = if a[i] == b[j] {
                t[(i + 1) * w + j + 1] + 1
            } else {
                t[(i + 1) * w + j].max(t[i * w + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < n && j < m {
        if a[i] == b[j] {
            out.push((Op::Eq, a[i]));
            i += 1;
            j += 1;
        } else if t[(i + 1) * w + j] >= t[i * w + j + 1] {
            out.push((Op::Del, a[i]));
            i += 1;
        } else {
            out.push((Op::Ins, b[j]));
            j += 1;
        }
    }
    while i < n {
        out.push((Op::Del, a[i]));
        i += 1;
    }
    while j < m {
        out.push((Op::Ins, b[j]));
        j += 1;
    }
    out
}

pub fn unified(name_a: &str, name_b: &str, a: &str, b: &str) -> String {
    let la: Vec<&str> = a.lines().collect();
    let lb: Vec<&str> = b.lines().collect();
    let ops = script(&la, &lb);
    if ops.iter().all(|(o, _)| *o == Op::Eq) {
        return String::new();
    }
    const CTX: usize = 3;
    // indices of changed ops
    let changed: Vec<usize> = ops
        .iter()
        .enumerate()
        .filter(|(_, (o, _))| *o != Op::Eq)
        .map(|(i, _)| i)
        .collect();
    // group into hunks of op ranges
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for &c in &changed {
        let lo = c.saturating_sub(CTX);
        let hi = (c + CTX + 1).min(ops.len());
        match ranges.last_mut() {
            Some(last) if lo <= last.1 => last.1 = hi,
            _ => ranges.push((lo, hi)),
        }
    }
    let mut out = format!("--- {}\n+++ {}\n", name_a, name_b);
    for (lo, hi) in ranges {
        let a_start = ops[..lo].iter().filter(|(o, _)| *o != Op::Ins).count();
        let b_start = ops[..lo].iter().filter(|(o, _)| *o != Op::Del).count();
        let a_len = ops[lo..hi].iter().filter(|(o, _)| *o != Op::Ins).count();
        let b_len = ops[lo..hi].iter().filter(|(o, _)| *o != Op::Del).count();
        let sa = if a_len == 0 { a_start } else { a_start + 1 };
        let sb = if b_len == 0 { b_start } else { b_start + 1 };
        out.push_str(&format!("@@ -{},{} +{},{} @@\n", sa, a_len, sb, b_len));
        for (o, l) in &ops[lo..hi] {
            let p = match o {
                Op::Eq => ' ',
                Op::Del => '-',
                Op::Ins => '+',
            };
            out.push(p);
            out.push_str(l);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_is_empty() {
        assert_eq!(unified("a", "b", "x\ny\n", "x\ny\n"), "");
    }

    #[test]
    fn single_change() {
        let d = unified("a", "b", "one\ntwo\nthree\n", "one\n2\nthree\n");
        assert_eq!(d, "--- a\n+++ b\n@@ -1,3 +1,3 @@\n one\n-two\n+2\n three\n");
    }

    #[test]
    fn deletion_and_reproducible() {
        let a = "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n";
        let b = "1\n2\n3\n4\n6\n7\n8\n9\n10\n";
        let d1 = unified("a", "b", a, b);
        assert!(d1.contains("-5\n"));
        assert_eq!(d1, unified("a", "b", a, b));
    }
}
