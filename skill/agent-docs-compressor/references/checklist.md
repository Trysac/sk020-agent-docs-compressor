# Compression checklist

## Inventory
- Number every imperative sentence (I01, I02, ...). Include "never", "always", "must" and conditional rules.
- Note the line of each one.

## Compress
- Merge duplicates and near duplicates into one sentence.
- Delete filler: greetings, thanks, "this document describes".
- Move a section over 40 lines, or rarely needed detail, to `references/<topic>.md`.
- In the main file keep one line per moved topic: what it is and the link.
- Keep code blocks and commands byte for byte.
- Do not translate, change tone or reorder rules that depend on each other.

## Verify
- Every inventory number is in the new file or in a linked reference.
- Every link in the new file points to a file that exists.
- Every code block of the original appears unchanged.
- Show the unified diff and the token saving.

## Apply
- Ask for approval, keep `<file>.orig`, then replace.
