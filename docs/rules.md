# Rules

| Id | Severity | Flags | Fix |
|---|---|---|---|
| R01 | medium | the same instruction twice | keep the first, delete the copy |
| R02 | low | near duplicate (similarity 0.8 or more, 5 words or more) | merge into one sentence |
| R03 | medium | section over 40 body lines (heading level 2 or deeper, outermost only) | move to references/ and link |
| R04 | low | filler with no instruction | delete |
| R05 | high | a code block of the original has no byte-identical block in the new file | restore it byte for byte |
| R06 | high | an instruction of the original is missing from the new file and from refs | restore it inline or in a linked reference |

## What counts as an instruction

A sentence or list item that starts with an imperative verb (run, use, keep, ask, build...), contains a modal (must, should, never, always) or is a conditional clause (when X, run Y). Instructions get stable ids I001, I002... in file order.

## Matching

An instruction of the original is preserved when its normalized text (lowercase, no punctuation) is contained in the new file, or when a sentence there has similarity 0.8 or more (Dice over words and word pairs, plural s ignored). It is moved when found in the refs directory instead.

## Examples

R01: "Always run the tests before you commit." appears on lines 6 and 40.
R03: a "## Deployment" section of 60 lines becomes `Details: [Deployment](references/deployment.md)`.
R05: `make test` became `make test --quiet`: the command changed, so the rewrite is rejected.
R06: "Never push directly to main." is gone from the new file and not in references.
