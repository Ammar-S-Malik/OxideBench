#!/bin/sh
# Mutation-test tasks: run cargo-mutants on each task's reference solution
# with its hidden tests, and list the mutants the tests fail to catch.
# A "missed" mutant is a changed reference that still passes every test:
# either a test is missing or the change makes no difference.
#
# usage: scripts/mutants.sh tasks/<category>/<id> [more task folders...]
# needs: cargo install cargo-mutants
# Runs the reference code directly on this machine: only for tasks you trust.
# A miss in code the starter already gives the model unchanged (such as a
# provided `Display` impl) is expected and needs no new test.
set -eu
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
status=0
for task in "$@"; do
  id=$(basename "$task")
  crate="$work/$id"
  cp -r "$task/reference" "$crate"
  rm -rf "$crate/target"
  cp -r "$task/tests" "$crate/tests"
  out="$work/$id-out"
  cargo mutants --dir "$crate" --output "$out" --no-shuffle --timeout 120 \
    --test-tool cargo >/dev/null 2>&1 || true
  missed="$out/mutants.out/missed.txt"
  caught=$(wc -l < "$out/mutants.out/caught.txt" 2>/dev/null || echo 0)
  n=$(wc -l < "$missed" 2>/dev/null || echo 0)
  echo "$task: caught $caught, missed $n"
  if [ "$n" -gt 0 ]; then
    sed 's/^/    /' "$missed"
    status=1
  fi
done
exit $status
