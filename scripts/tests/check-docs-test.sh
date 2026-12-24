#!/usr/bin/env bash
# Tests the rules of scripts/check-docs.sh on READMEs, links to a section and
# paragraphs, on a stand-in repository. Needs bash, git and awk.
# Usage: scripts/tests/check-docs-test.sh
# The pages hold backquotes, never expansions.
# shellcheck disable=SC2016
set -euo pipefail

cd "$(dirname "$0")/../.."
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1

checks=0
failures=0
fail() {
  echo "FAIL $*" >&2
  failures=$((failures + 1))
}

repo="$tmp_dir/repo"
mkdir -p "$repo/scripts" "$repo/docs/adr" "$repo/studio/guides" "$repo/games/toy/guides" "$repo/games/toy/releases"
cp scripts/check-docs.sh scripts/results-tables.sh "$repo/scripts/"
cd "$repo"
git init -q

# words <number>: that many words on lines of ten.
words() { awk -v n="$1" 'BEGIN { for (i = 1; i <= n; i++) printf "word%s", i % 10 ? " " : "\n"; print "" }'; }

pages() {
  printf '# Decision records\n' >docs/adr/README.md
  printf '# Architecture\n\ncheck-docs.sh and results-tables.sh\n' >docs/ARCHITECTURE.md
  printf '# Project\n\n`toy-v001`\n\n## Try it\n\nnow\n\n## Read more\n\n[scripts](docs/ARCHITECTURE.md)\n' >README.md
  printf '# Studio\n\n## Try it\n\n## Read more\n\n[app](guides/app.md)\n' >studio/README.md
  printf '# The app\n\n## Two `engines`, one [page](../README.md)!\n\n### Same\n\n### Same\n\n## Ends 3×3 ##\n' >studio/guides/app.md
  printf '# Toy\n\n**Current release:** [`toy-v001`](releases/toy-v001.rs)\n\n## Try it\n\n## Read more\n\n[bots](guides/bots.md)\n' >games/toy/README.md
  printf '# Bots\n\n[up](#bots)\n' >games/toy/guides/bots.md
  echo 'fn main() {}' >games/toy/releases/toy-v001.rs
}

# check <description> <text a FAIL line must hold, or "" for no problem>
check() {
  local output status=0
  checks=$((checks + 1))
  git add -A
  output="$(scripts/check-docs.sh 2>&1)" || status=$?
  if [[ -z $2 ]]; then
    ((status == 0)) || fail "$1: wanted no problem: $output"
  elif ((status != 1)) || ! grep -qF -- "FAIL $2" <<<"$output"; then
    fail "$1: wanted 'FAIL $2' (status $status): $output"
  elif (($(grep -c '^FAIL' <<<"$output") != 1)); then
    fail "$1: wanted one problem: $output"
  fi
  pages
}

pages
check "all right" ""

# READMEs of one page.
words 589 >>README.md
check "a README of 600 words" ""
words 600 >>README.md
check "a long root README" "README.md: 611 words (limit 600)"
words 600 >>studio/README.md
check "a long studio README" "studio/README.md: 609 words"
words 600 >>games/toy/README.md
check "a long game README" "games/toy/README.md: 612 words"
words 700 >>studio/guides/app.md
check "a long guide" ""
sed -i 's/^## Read more/## More/' studio/README.md
check "no Read more" "studio/README.md: no section '## Read more'"
sed -i 's/^## Try it/### Try it/' README.md
check "no Try it" "README.md: no section '## Try it'"
sed -i '/^## Try it/d' games/toy/README.md
check "no Try it in a game with a release" "games/toy/README.md: no section '## Try it'"
sed -i '/^## Try it/d; /Current release/d' games/toy/README.md
rm games/toy/releases/toy-v001.rs
check "no Try it in a game with none" ""
printf '# Arena\n' >games/toy/guides/arena.md
check "a guide not linked" "games/toy/README.md: does not link the guide games/toy/guides/arena.md"
rm games/toy/guides/arena.md

# Links to a section.
link() { printf '\n[there](%s)\n' "$1" >>docs/ARCHITECTURE.md; }
link ../studio/guides/app.md#two-engines-one-page
link ../studio/guides/app.md#same
link ../studio/guides/app.md#same-1
link ../studio/guides/app.md#ends-3×3
link ../studio/guides/app.md#ends-3%C3%973
link '#architecture'
check "links to sections" ""
link ../studio/guides/app.md#three-engines
check "no such section" "docs/ARCHITECTURE.md: line 5: broken link ../studio/guides/app.md#three-engines (no such section in studio/guides/app.md)"
link '#gone'
check "no such section in the page" "docs/ARCHITECTURE.md: line 5: broken link #gone (no such section in docs/ARCHITECTURE.md)"
link ../studio/guides/app.md#same-2
check "one heading too far" "docs/ARCHITECTURE.md: line 5: broken link ../studio/guides/app.md#same-2"
link ../games/toy/releases/toy-v001.rs#L1
check "a line of a source file" ""
printf '\n```md\n[there](#gone)\n```\n' >>docs/ARCHITECTURE.md
check "a link in code" ""
mkdir -p docs/research games/toy/research
printf '[old](../ARCHITECTURE.md#gone) [here](#gone)\n' >docs/adr/template.md
check "a decision record keeps its links" ""
rm docs/adr/template.md

# Paragraphs.
{ echo; head -c 700 /dev/zero | tr '\0' x; echo; } >>docs/ARCHITECTURE.md
check "a paragraph at the limit" ""
{ echo; head -c 701 /dev/zero | tr '\0' x; echo; } >>docs/ARCHITECTURE.md
check "a paragraph too long" "docs/ARCHITECTURE.md:5: a paragraph of 701 characters"

if ((failures > 0)); then
  echo "docs check test: $failures of $checks checks failed" >&2
  exit 1
fi
echo "docs check test: all $checks checks passed"
