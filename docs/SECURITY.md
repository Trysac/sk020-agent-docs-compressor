# Security and threat model

## Threat model

`agent-docs-compressor` reads files that may come from untrusted repositories or pipelines.

## Guarantees

1. Input files are parsed as text; their content is never executed.
2. No network access and no process execution: the crate uses only the standard library.
3. Only the `split` command writes files, and only inside the output directory the user names.
4. clippy, semgrep, gitleaks, cargo-audit and osv-scanner run in the gate on every change.
