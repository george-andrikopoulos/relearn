#!/usr/bin/env bash
# run.sh — every Rust case through Clippy, with the lint table a project copies.
#
#   bash run.sh     0 every case as named / 1 one is not / 2 a tool is missing
#
# A hit case must be reported by its own lint, read from the JSON output, so an
# unrelated error is not taken for the mistake. A clean case must pass with every
# warning denied. Needs no network: the cases use the standard library only.

set -u
cd "$(dirname "$0")" || exit 2

if ! cargo clippy --version >/dev/null 2>&1; then
    echo "UNCHECKED: cargo clippy is not installed, so no case ran"
    exit 2
fi

work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
mkdir "$work/src"
{
    printf '[package]\nname = "case"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n\n'
    cat Cargo.lints.toml
} > "$work/Cargo.toml"

# clippy <case file> [extra flags]: the JSON output in $work/out.
clippy() {
    cp "$1" "$work/src/lib.rs"
    shift
    CARGO_TARGET_DIR="$work/target" cargo clippy --quiet --offline \
        --manifest-path "$work/Cargo.toml" --message-format json -- "$@" \
        > "$work/out" 2> "$work/err"
}

failed=0
ran=0
while IFS=$'\t' read -r tag _kind id _rest; do
    [ "$tag" = tag ] && continue
    cases="cases/${tag#R:}"
    verdict=ok
    if clippy "$cases/hit.rs" </dev/null; then
        verdict="the hit case passed"
    elif ! grep -qF "\"code\":\"$id\"" "$work/out"; then
        verdict="the hit case failed without $id"
    elif ! clippy "$cases/clean.rs" -D warnings </dev/null; then
        verdict="the clean case was reported"
    fi
    echo "$tag  $id  $verdict"
    [ "$verdict" = ok ] || failed=$((failed + 1))
    ran=$((ran + 1))
done < controls.tsv

echo "rust: $ran control(s), $failed not as named"
[ "$ran" -gt 0 ] && [ "$failed" -eq 0 ]
