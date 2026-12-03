# sk020-agent-docs-compressor

Compress SKILL.md, AGENTS.md and CLAUDE.md without losing instructions. `adc` finds redundancy, proposes moving long sections into `references/` (progressive disclosure) and verifies a rewrite: every instruction of the original must still be in the new file or in a linked reference, and every code block must be byte-identical. Deterministic, offline, no dependencies (Rust, std only).

It reads files as text. It never rewrites your original, never reads environment variables, never uses the network and never executes what it reads.

## Install

```
cargo build --release    # Rust stable, no crates
```

Lite skill without compiling: copy `skill/agent-docs-compressor/` into your skills folder and run `sh scripts/analyze.sh <file.md>` (rules R01 and R03).

## Usage

```
adc analyze <file> [--format json|md]
adc split   <file> --out <dir>
adc verify  <original> <new> [--refs <dir>] [--format json|md]
adc diff    <original> <new>
adc --version | --help
```

Typical flow: `analyze` to see the waste, `split` to get a proposed main file plus reference files, then `verify` the result against the original.

```
# Verification
- R06 [high] original.md:6: instruction lost: Never push directly to main.
  Fix: restore it inline or in a linked reference.
```

`verify` prints an inventory: instructions found, preserved, moved to references, lost; code blocks altered; tokens before and after (bytes/4).

## Rules

R01 exact duplicate, R02 near duplicate, R03 section over 40 lines, R04 filler, R05 code block changed, R06 instruction lost. Details in [docs/rules.md](docs/rules.md).

## Exit codes

0 clean, 1 findings or losses, 2 usage or input error (missing file, broken link in the new file). `diff` always exits 0.

## More

- [docs/usage.md](docs/usage.md) CLI reference, JSON schema, related repositories
- [docs/rules.md](docs/rules.md) rules with examples
- [docs/process-log.md](docs/process-log.md) how this was built
- [skill/](skill/agent-docs-compressor/) the free lite skill

MIT licensed. A clean result means no instruction was lost by text matching, not that the rewrite is good.
