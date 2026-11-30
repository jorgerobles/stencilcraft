#!/usr/bin/env bash
# Phase 2.2 verification helper. Lives in the planning tree, NEVER in the code repository (AGENTS 35).
#
#   verify-move.sh baseline     capture the baseline of the UI port worktree into $BASELINE_DIR
#   verify-move.sh check        re-collect and diff against the baseline; exit 0 only if identical
#   verify-move.sh purity [P]   prove the last commit (HEAD vs P, default HEAD~1) is a pure move
#   verify-move.sh strings [P]  prove the last commit changed no string literal (labels, keys)
#   verify-move.sh fnlen FILE   function lengths in FILE, longest first
#
# The UI port worktree's .git file points at a missing path, so every git call goes through G().
set -uo pipefail

GITDIR=/Users/ext-jorge.robles/Downloads/lasercraft/refs/stencilcraft/.git/worktrees/stencilcraft-ui-port
W=/Users/ext-jorge.robles/Downloads/lasercraft/worktrees/stencilcraft-ui-port
B=${BASELINE_DIR:-$HOME/.cache/stencilcraft-02.2-baseline}
EXPECTED_TESTS=${EXPECTED_TESTS:-224}

G() { git --git-dir="$GITDIR" --work-tree="$W" "$@"; }
cd "$W" || exit 2

collect() { # $1 = output dir
  local d=$1
  mkdir -p "$d"
  cargo fmt --all -- --check >/dev/null 2>&1; echo "fmt exit $?" > "$d/fmt.txt"
  cargo clippy -p stencilcraft --all-targets -- -D warnings 2>&1 | grep -E '^(error|warning)' | sort > "$d/clippy.txt"
  cargo test -p stencilcraft --bin stencilcraft -- --list 2>/dev/null | grep ': test$' | sort > "$d/tests.txt"
  cargo test -p stencilcraft --bin stencilcraft specs -- --nocapture 2>&1 \
    | grep -E '^gherkin:|^(inspector|menus_and_panels).*feature:[0-9]+' | sort > "$d/gherkin.txt"
  cargo test -p stencilcraft 2>&1 | grep -E '^test result' | sed -E 's/; finished in.*//' > "$d/test_result.txt"
  { echo "test_attrs $(grep -r '#\[test\]' apps/stencilcraft/src | wc -l | tr -d ' ')"
    echo "ignore_attrs $(grep -rn '#\[ignore' apps/stencilcraft/src | wc -l | tr -d ' ')"
    echo "listed_tests $(wc -l < "$d/tests.txt" | tr -d ' ')"
    echo "scenarios $(cat apps/stencilcraft/specs/features/*.feature | grep -cE '^[[:space:]]*Scenario')"
  } > "$d/counts.txt"
  cargo xtask layers 2>&1 | tail -1 > "$d/layers.txt"
}

case "${1:-}" in
  baseline)
    rm -rf "$B"; collect "$B"
    G rev-parse HEAD > "$B/head.txt"
    echo "baseline captured in $B at $(cat "$B/head.txt")"
    grep -H . "$B"/*.txt | sed "s#$B/##"
    ;;
  check)
    [ -d "$B" ] || { echo "no baseline in $B: run 'baseline' first"; exit 2; }
    N=$(mktemp -d); collect "$N"; rc=0
    for f in fmt clippy tests gherkin test_result counts layers; do
      if diff "$B/$f.txt" "$N/$f.txt" > "$N/$f.diff"; then echo "OK    $f"; else echo "FAIL  $f"; cat "$N/$f.diff"; rc=1; fi
    done
    t=$(grep '^test_attrs' "$N/counts.txt" | cut -d' ' -f2)
    l=$(grep '^listed_tests' "$N/counts.txt" | cut -d' ' -f2)
    [ "$t" = "$EXPECTED_TESTS" ] && [ "$l" = "$EXPECTED_TESTS" ] && echo "OK    test count $EXPECTED_TESTS" \
      || { echo "FAIL  test count: #[test]=$t listed=$l expected=$EXPECTED_TESTS"; rc=1; }
    rm -rf "$N"; exit $rc
    ;;
  purity)
    P=${2:-HEAD~1}
    files=$(G diff --name-only "$P" HEAD -- 'apps/stencilcraft/src/*.rs')
    [ -n "$files" ] || { echo "no .rs change between $P and HEAD"; exit 2; }
    echo "files touched: $(echo $files)"
    norm() { sed -E 's/^[[:space:]]+//; s/[[:space:]]+$//; s/pub\(crate\) //g; s/pub\(super\) //g; s/crate:://g; s/super:://g' | grep -v '^$' | sort; }
    old=$(mktemp); new=$(mktemp)
    for f in $files; do G show "$P:$f" 2>/dev/null; done | norm > "$old"
    for f in $files; do [ -f "$f" ] && cat "$f"; done | norm > "$new"
    echo "diffstat (rename detection on):"; G diff -M --stat "$P" HEAD -- 'apps/stencilcraft/src/*.rs'
    # allowed residue: use/mod lines, impl header, closing braces, bare identifier lines inside use lists
    residue=$(diff "$old" "$new" | grep -E '^[<>]' \
      | grep -vE '^[<>] (use |mod |impl StencilApp \{|\}|\};|[A-Za-z_][A-Za-z0-9_:]*( as _)?,?$)' || true)
    rm -f "$old" "$new"
    if [ -z "$residue" ]; then echo "PURE: only use/mod/impl-header/brace lines differ (after stripping visibility and crate:: prefixes)"; exit 0; fi
    echo "REVIEW: these lines differ; each must be justified in the SUMMARY as rustfmt re-wrapping, a path prefix or a visibility change, never logic:"
    echo "$residue"; exit 1
    ;;
  strings)
    P=${2:-HEAD~1}
    files=$(G diff --name-only "$P" HEAD -- 'apps/stencilcraft/src/*.rs')
    [ -n "$files" ] || { echo "no .rs change between $P and HEAD"; exit 2; }
    lits() { grep -oE '"([^"\\]|\\.)*"' | sort; }
    old=$(mktemp); new=$(mktemp)
    for f in $files; do G show "$P:$f" 2>/dev/null; done | lits > "$old"
    for f in $files; do [ -f "$f" ] && cat "$f"; done | lits > "$new"
    if diff "$old" "$new"; then echo "SAME: identical multiset of string literals (labels, ids, keys) in $(echo $files)"; rc=0; else echo "DIFFERENT string literals: a split must not change them"; rc=1; fi
    rm -f "$old" "$new"; exit $rc
    ;;
  fnlen)
    f=${2:?usage: fnlen <file>}
    awk '
      match($0, /^ *(pub(\([a-z]+\))? )?(const )?fn [A-Za-z0-9_]+/) { ind=match($0,/[^ ]/)-1; name=$0; sub(/^ *(pub(\([a-z]+\))? )?(const )?fn /,"",name); sub(/[^A-Za-z0-9_].*/,"",name); start=NR; cur=ind; cname=name; open=1 }
      open && $0 ~ "^" sprintf("%" cur "s", "") "}$" { printf "%5d %s\n", NR-start+1, cname; open=0 }
    ' "$f" | sort -rn
    ;;
  *) sed -n 2,10p "$0"; exit 2 ;;
esac
