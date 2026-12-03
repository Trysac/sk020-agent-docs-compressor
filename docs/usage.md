# Usage

## Commands

```
adc analyze <file> [--format json|md]
adc split   <file> --out <dir>
adc verify  <original> <new> [--refs <dir>] [--format json|md]
adc diff    <original> <new>
adc --version | --help
```

`split` writes `<dir>/<slug>.md` for each long section and `<dir>/_proposed-<name>`, a main file where each long body is replaced by a `Details:` link. The original is never touched.

`verify` resolves links in the new file next to it, falling back to `--refs <dir>`. A broken link is an error (exit 2), not a loss.

## Flags

| Flag | Effect |
|---|---|
| `--format json` or `md` | output format, default md |
| `--out <dir>` | where split writes |
| `--refs <dir>` | folder with moved details (.md read recursively) |

## JSON schema

```
{"tool":"adc","version":"1.0.0","command":"analyze|verify","file":"...",
 "tokens":N,"instructions":N,"findings":[{"rule","severity","line","excerpt","fix"}],
 "inventory":[...],
 "summary":{"instructions","preserved","moved","lost","code_blocks","code_altered",
            "tokens_before","tokens_after","saved_percent"}}
```

Findings are sorted by line and rule, so two runs are byte-identical.

## Safety properties

The tool reads bytes and compares text. It does not rewrite the original, does not execute anything it reads, does not read environment variables and does not open network connections.

## Exit codes

0 clean, 1 findings or losses, 2 usage or input error. `diff` exits 0.

## Related repositories

- u101-prompt-compressor compresses prompts in Python with filler rules; sk020 works on agent context files with an instruction inventory and progressive disclosure.
- u211-doc-section-diff compares document versions by section; sk020 verifies that no instruction was lost.
- u029-skill-linter lints skills and does not rewrite them.
