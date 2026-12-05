# Architecture

## Overview

`agent-docs-compressor` (`sk020`) is a zero-dependency Rust command-line tool (binary `adc`). Compress SKILL.md, AGENTS.md and CLAUDE.md without losing instructions. `adc` finds redundancy, proposes moving long sections into `references/` (progressive disclosure) and verifies a rewrite: every instruction of the original must still be in the new file or in a linked reference, and every code block must be byte-identical. Deterministic, offline, no dependencies (Rust, std only).

## Components

| Path | Role |
|---|---|
| `src/analyze.rs` | `adc analyze`: R01 duplicates, R02 near duplicates, R03 long sections, R04 filler. |
| `src/diff.rs` | Unified diff (3 lines of context) built from a longest common subsequence. |
| `src/lib.rs` | Library root; declares the modules below so they are unit-tested and documented. |
| `src/main.rs` | Thin `adc` binary: parses arguments, calls the library and maps results to exit codes. |
| `src/md.rs` | Markdown helpers: lines, fences, sections, sentences, instructions, similarity. |
| `src/report.rs` | Findings and output helpers shared by commands. |
| `src/split.rs` | `adc split`: write long sections to files and a proposed main file. Never edits the original. |
| `src/verify.rs` | `adc verify`: every instruction and code block of the original must survive. |
| `tests/` | End-to-end tests that run the built binary over `testdata/` fixtures. |
| `testdata/` | Fixtures for unit and end-to-end tests. |
| `skill/` | Agent skill (`SKILL.md` and helper scripts) that wraps the CLI. |

The binary is a thin layer over the library crate, so every rule is unit-tested in process and the
end-to-end tests only check the command-line contract. Rules are identified as `SK020-Rnn`;
[rules.md](rules.md) lists them and [usage.md](usage.md) shows the commands, flags and exit codes.
