# Project record

## Objective

Compress SKILL.md, AGENTS.md and CLAUDE.md without losing instructions. `adc` finds redundancy, proposes moving long sections into `references/` (progressive disclosure) and verifies a rewrite: every instruction of the original must still be in the new file or in a linked reference, and every code block must be byte-identical. Deterministic, offline, no dependencies (Rust, std only).

## Scope

- In scope: the commands documented in [README.md](../README.md) and [usage.md](usage.md), tested.
- Out of scope: anything that needs dependencies, network or code execution without an accepted ADR.

## Timeline

| Date | Event |
|---|---|
| 2026 | Repository created as a skill utility. |
| 2026-12-05 | Standard gate program, library split and central CI added (ADR 0002). |

## Effort metrics

Measured values only; a value that has not been measured stays "pending measurement".

| Metric | Value |
|---|---|
| Tokens (input / output) | pending measurement |
| Hours (human) | pending measurement |
| Cost (USD) | pending measurement |
