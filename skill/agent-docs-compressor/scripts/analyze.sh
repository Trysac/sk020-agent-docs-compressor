#!/bin/sh
# Lite analysis of a context file (SKILL.md, AGENTS.md, CLAUDE.md).
# R01 duplicated line, R03 section over 40 lines. Also prints approximate tokens.
# Usage: sh analyze.sh <file.md>
# Reads the file as text only. Exit 0 no findings, 1 findings, 2 usage error.
file=${1:-}
if [ -z "$file" ] || [ ! -f "$file" ]; then
  echo "usage: sh analyze.sh <file.md>" >&2
  exit 2
fi
out=$(mktemp)
trap 'rm -f "$out"' EXIT
bytes=$(wc -c < "$file" | tr -d ' ')
echo "tokens (approx, bytes/4): $(( (bytes + 3) / 4 ))"
awk -v name="$file" '
function hit(rule, line, msg) { print rule " " name ":" line " " msg }
function flush(   n) {
  if (title != "" && count > 40) hit("R03", start, "section \"" title "\" has " count " lines (fix: move it to references/ and link it)")
}
{
  line = $0
  if (line ~ /^[ \t]*(```|~~~)/) { fence = !fence; next }
  if (fence) next
  if (line ~ /^#+ /) {
    flush()
    title = line
    sub(/^#+ +/, "", title)
    start = NR
    count = 0
    next
  }
  count++
  key = tolower(line)
  sub(/^[ \t]*([-*+]|[0-9]+[.)]) +/, "", key)
  gsub(/[^a-z0-9]+/, " ", key)
  sub(/^ +/, "", key)
  sub(/ +$/, "", key)
  n = split(key, w, " ")
  if (n < 3) next
  if (key in seen) hit("R01", NR, "duplicate of line " seen[key] ": " substr(line, 1, 60) " (fix: keep one copy)")
  else seen[key] = NR
}
END { flush() }' "$file" > "$out"
cat "$out"
if [ -s "$out" ]; then
  echo "RESULT findings"
  exit 1
fi
echo "RESULT clean"
