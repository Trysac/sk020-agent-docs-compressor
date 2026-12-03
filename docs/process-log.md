# Process log

## Time

- Start: 2026-12-03T01:37:53Z
- End: 2026-12-03T01:44:19Z
- Total: 6 minutes

## Tokens

Builder agent total: 96,556 tokens and 142 tool calls across 3 repos (sk002, sk005, sk020), about 32,200 tokens per repo. The orchestrator measured this from the agent usage report; per-repo values are an even split, not separate measurements.

## Errors, causes and fixes

| step | error | cause | fix |
|---|---|---|---|
| build | unterminated char literal in split.rs | the shell collapsed the double backslash in `'\\'` | rewrote it with the editor tool |
| unit tests | altered_code_is_r05 failed | substring match let "make test" match "make test-all" | compare whole code-block bodies for equality |
| e2e tests | unexpected R06 on good rewrite | fixtures dropped the "Build and test with:" instruction | added the line to the fixtures |
| e2e tests | good_rewrite_without_refs expected R06 | a broken link gives exit 2, not a loss | test now expects exit 2 |
| packaging | scripts/check.sh created empty | heredoc with no body | rewrote it with the Write tool |

## Decisions

- Instruction = imperative verb, modal or conditional clause; ids I001.. in file order.
- Preserved = normalized substring or Dice similarity 0.8 or more; code blocks must match byte for byte.
- Tokens are bytes/4 rounded up, an estimate, stated as such.
- split never edits the original; it writes a proposed file next to the sections.
- A broken link in the new file is exit 2, so a missing reference cannot pass as clean.
- The lite script covers R01 and R03 in awk; the pro pack adds an inventory and a verify script.
- Pro fixtures live in tests/fixtures, not in scripts/.

## Verification

- `sh scripts/check.sh`: build, 22 unit and 15 e2e tests, byte-identical double run, binary exit codes 0/1/2, lite script syntax, rules and determinism: check OK.
- Pro: `sh tests/run-tests.sh` in sk-agensi-packs/sk020/agent-docs-compressor.
