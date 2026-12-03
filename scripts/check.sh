#!/bin/sh
# Full local validation: build, unit and e2e tests, lite script, determinism.
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
cargo build -q
log=$(mktemp)
trap 'rm -f "$log" "$log.1" "$log.2"' EXIT
cargo test -q > "$log" 2>&1 || { cat "$log" >&2; echo "tests failed" >&2; exit 1; }
grep -c "test result: ok" "$log" > /dev/null
bin=target/debug/adc
# determinism: two runs, byte-identical
$bin verify testdata/original.md testdata/lost-rule.md --format json > "$log.1" || [ $? -eq 1 ]
$bin verify testdata/original.md testdata/lost-rule.md --format json > "$log.2" || [ $? -eq 1 ]
cmp "$log.1" "$log.2"
# exit codes through the real binary
$bin analyze testdata/compact.md > /dev/null
rc=0; $bin verify testdata/original.md testdata/lost-rule.md > /dev/null || rc=$?
[ "$rc" -eq 1 ] || { echo "expected exit 1, got $rc" >&2; exit 1; }
rc=0; $bin analyze testdata/does-not-exist.md > /dev/null 2>&1 || rc=$?
[ "$rc" -eq 2 ] || { echo "expected exit 2, got $rc" >&2; exit 1; }
# lite script
for f in skill/agent-docs-compressor/scripts/*.sh; do sh -n "$f"; done
sh skill/agent-docs-compressor/scripts/analyze.sh testdata/compact.md > /dev/null
rc=0; out=$(sh skill/agent-docs-compressor/scripts/analyze.sh testdata/dup-rule.md) || rc=$?
echo "$out" | grep -q 'R01' || { echo "lite analyze.sh missed R01" >&2; exit 1; }
[ "$rc" -eq 1 ] || { echo "lite analyze.sh should exit 1" >&2; exit 1; }
o1=$(sh skill/agent-docs-compressor/scripts/analyze.sh testdata/long-section.md || true)
o2=$(sh skill/agent-docs-compressor/scripts/analyze.sh testdata/long-section.md || true)
[ "$o1" = "$o2" ] || { echo "lite analyze.sh not deterministic" >&2; exit 1; }
echo "$o1" | grep -q 'R03' || { echo "lite analyze.sh missed R03" >&2; exit 1; }
echo "check: OK"
