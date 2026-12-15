#!/bin/sh
# Build the Rust static library and generate the Xcode project. This script does
# not invoke xcodebuild, install an app, boot a simulator, or run UI tests.
set -eu

toolchain=1.100.1
target=aarch64-apple-ios-sim
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
adapter_root=$(CDPATH= cd -- "$here/../.." && pwd -P)
manifest="$here/Cargo.toml"
ios_dir="$here/ios"

command -v rustup >/dev/null 2>&1 || {
    echo "rustup is required." >&2
    exit 1
}
command -v cargo >/dev/null 2>&1 || {
    echo "cargo is required." >&2
    exit 1
}
command -v python3 >/dev/null 2>&1 || {
    echo "python3 is required to read Cargo metadata." >&2
    exit 1
}
command -v xcodegen >/dev/null 2>&1 || {
    echo "xcodegen is required. Install it with: brew install xcodegen" >&2
    exit 1
}

export RUSTC="$(rustup which --toolchain "$toolchain" rustc)"
export RUSTDOC="$(rustup which --toolchain "$toolchain" rustdoc)"
export IPHONEOS_DEPLOYMENT_TARGET=16.0
export CARGO_TARGET_DIR="${SDUI_VALIDATION_TARGET_DIR:-$adapter_root/target/ios-validation}"

rustup target add --toolchain "$toolchain" "$target"

rustup run "$toolchain" cargo build \
    --manifest-path "$manifest" \
    --locked \
    --lib \
    --target "$target" \
    -j 2

gpui_mobile_manifest=$(rustup run "$toolchain" cargo metadata \
    --manifest-path "$manifest" \
    --locked \
    --format-version 1 \
    | python3 -c '
import json
import sys

matches = [package["manifest_path"] for package in json.load(sys.stdin)["packages"]
           if package["name"] == "gpui-mobile"]
if len(matches) != 1:
    raise SystemExit(f"expected one gpui-mobile package in Cargo metadata, found {len(matches)}")
print(matches[0])
')
GPUI_MOBILE_ROOT=$(CDPATH= cd -- "$(dirname -- "$gpui_mobile_manifest")" && pwd -P)
SDUI_RUST_LIBRARY="$CARGO_TARGET_DIR/$target/debug/libelysdui_gpui_ios_validation.a"

test -f "$SDUI_RUST_LIBRARY" || {
    echo "Rust static library was not produced: $SDUI_RUST_LIBRARY" >&2
    exit 1
}

(
    cd "$ios_dir"
    GPUI_MOBILE_ROOT="$GPUI_MOBILE_ROOT" \
        SDUI_RUST_LIBRARY="$SDUI_RUST_LIBRARY" \
        xcodegen generate --spec project.yml
)

printf '%s\n' "Generated $ios_dir/SDUIValidation.xcodeproj"
