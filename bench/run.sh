#!/bin/sh
# Compares the speed with Go and Rust: bench/run.sh
#
# They take turns, three times each, and the best counts.
set -eu
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

binx build speed.bx -o "$work/binx" > /dev/null
binx build --unchecked speed.bx -o "$work/tuned" > /dev/null
(cd go && go build -o "$work/go" .)
(cd rust && cargo build --release --quiet)
rust="${CARGO_TARGET_DIR:-rust/target}/release/bench"

for round in 1 2 3; do
  "$work/binx" | sed 's/^/binx	/' >> "$work/all"
  "$work/tuned" | sed 's/^/tuned	/' >> "$work/all"
  "$work/go" | sed 's/^/go	/' >> "$work/all"
  "$rust" croner | sed 's/^/croner	/' >> "$work/all"
  "$rust" cron | sed 's/^/crate	/' >> "$work/all"
done

uptime
echo "| Nanoseconds | cron | cron (tuned) | Go | Rust, croner | Rust, cron |"
echo "|---|---|---|---|---|---|"
awk -F '\t' '
  !($2 in seen) { seen[$2] = 1; names[++n] = $2 }
  !(($1, $2) in best) || $3 < best[$1, $2] { best[$1, $2] = $3 }
  { sums[$2] = sums[$2] index(sums[$2], $4) ? sums[$2] : sums[$2] " " $4 }
  END {
    for (i = 1; i <= n; i++) {
      k = names[i]
      print "| " k " | " best["binx", k] " | " best["tuned", k] " | " best["go", k] " | " best["croner", k] " | " best["crate", k] " |"
    }
    for (i = 1; i <= n; i++) if (split(sums[names[i]], a, " ") > 1) print "different answers: " names[i] ":" sums[names[i]]
  }' "$work/all"
