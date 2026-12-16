#!/bin/sh
# Vendors exactly the crate versions locked by every task's starter, so the
# grading container can build offline with --frozen.
set -eu
set -- /bench/tasks/*/*/starter/Cargo.toml
first=$1
shift
for m in "$@"; do
    set -- "$@" --sync "$m"
    shift
done
mkdir -p /opt/vendor
cargo vendor --locked --versioned-dirs --manifest-path "$first" "$@" /opt/vendor > /dev/null
echo "vendored $(ls /opt/vendor | wc -l) crates"
