#!/usr/bin/env bash
# Compiles every ```rust snippet in the decks.
# Snippets containing "does not compile" must fail; all others must build.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
fail=0; n=0
for deck in [0-9]*.md; do
  awk -v dir="$tmp" -v deck="${deck%.md}" '
    /^```rust$/ {inb=1; i++; f=sprintf("%s/%s_%02d.rs", dir, deck, i); next}
    /^```$/ && inb {inb=0; close(f); next}
    inb {print > f}
  ' "$deck"
done
for f in "$tmp"/*.rs; do
  n=$((n+1)); name=$(basename "$f")
  if grep -q "does not compile" "$f"; then expect=fail; else expect=ok; fi
  if rustc --edition 2024 -A warnings -o "$tmp/bin" "$f" 2>/dev/null; then got=ok; else got=fail; fi
  if [ "$got" = "$expect" ]; then echo "PASS $name (expected $expect)"
  else echo "FAIL $name (expected $expect, got $got)"; fail=1; fi
done
echo "$n snippets checked"
exit $fail
