#!/bin/sh
# Restrict unstable rustdoc output to this audit, never to app builds.
set -eu
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-target}
for package in ely-gpui-component gpui-component gpui-kit; do
    RUSTC_BOOTSTRAP=1 rustup run 1.100.1 cargo rustdoc --locked --offline \
        -p "$package" --lib -- -Z unstable-options --output-format json
done
output="$target/gpui-api.json"
python3 scripts/audit_api.py "$target/doc" > "$output"
diff -u scripts/api-baseline.json "$output"
python3 -B scripts/check_review.py > "$target/gpui-methods.jsonl"
python3 -B scripts/semantic_audit.py "$target/gpui-methods.jsonl" --output "$target/gpui-semantic.json"
