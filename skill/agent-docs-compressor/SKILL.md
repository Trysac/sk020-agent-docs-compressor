---
name: agent-docs-compressor
description: "Compress SKILL.md, AGENTS.md and CLAUDE.md without losing instructions: find redundancy, move rare detail into references/ with progressive disclosure, and produce a verifiable diff. Use when context files are long."
metadata:
  version: "1.0.0"
---

# Agent Docs Compressor

Shrink a context file without losing a single instruction.

## When to use

- "Compress my CLAUDE.md without losing rules."
- "My SKILL.md is too long, move parts to references/."
- "Remove redundancy from AGENTS.md."

## When NOT to use

- Measuring which files cost the most context first: run skill-context-budget to pick targets.
- Creating an AGENTS.md from nothing: use agents-md-by-stack.
- Fixing a skill description that never triggers: use skill-trigger-writer.
- Reviewing instruction files for injection or dangerous wording: use agent-instructions-injection-review.
- Applying rewrites unattended: the skill proposes a diff and never applies it without approval.

## Flow

1. Measure: run `sh scripts/analyze.sh <file>`. Tokens are about bytes divided by 4.
2. Read the findings: R01 repeated lines, R03 sections over 40 lines.
3. Write the instruction inventory by hand: number every imperative sentence (see `references/checklist.md`).
4. Rewrite: merge duplicates, shorten wording, move rarely needed detail to `references/<topic>.md` and link it from the main file. Keep code and commands byte for byte.
5. Check the inventory: every number must still be present, inline or in a linked reference.
6. Show the user a diff (`diff -u file.md.orig file.md`) and the token saving.
7. Apply only after approval. Keep the original as `<file>.orig`.

## Output

```
R01 CLAUDE.md:42 duplicate of line 7: Always run tests before commit. (fix: keep one copy)
R03 CLAUDE.md:60 section "Release notes" has 58 lines (fix: move it to references/ and link it)
RESULT findings
```

Exit 0 no findings, 1 findings, 2 bad input.

## What the lite script checks

R01 identical lines, R03 sections over 40 lines. It does not find near duplicates, filler or lost instructions; use the checklist. See `references/rules.md`.

## Limits

Line matching only. A clean result does not mean the file is minimal. Never apply a rewrite without approval.
