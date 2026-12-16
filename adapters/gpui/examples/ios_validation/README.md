# iOS SDUI validation

This example builds the Rust validation library, generates an Xcode project, and
runs the generated UI-test bundle against an iPhone or iPad simulator. Cargo resolves the
component and mobile forks from the Git revisions pinned in Cargo.toml and
Cargo.lock. No sibling checkout or manual patch application is required.

## Build and generate

Requirements: macOS, Xcode with the iOS Simulator runtime, XcodeGen, Python 3,
and Rust 1.100.1.

~~~sh
rustup toolchain install 1.100.1
rustup target add --toolchain 1.100.1 aarch64-apple-ios-sim
brew install xcodegen

cd /path/to/elysdui/adapters/gpui/examples/ios_validation
./build.sh
~~~

The build script resolves gpui-mobile through locked Cargo metadata, writes
the static library below adapters/gpui/target/ios-validation, and generates
ios/SDUIValidation.xcodeproj.

## Build tests and run the generated xctestrun

Use these known simulator IDs:

~~~sh
PHONE_SIM=5CA6AE61-7D53-43F7-A513-B65D3A5FCB27
IPAD_SIM=BA5ADDD9-959E-4534-9B83-D3860C6E2B65
ROOT=/path/to/elysdui
EXAMPLE="$ROOT/adapters/gpui/examples/ios_validation"
DERIVED="$ROOT/adapters/gpui/target/ios-xcode"
~~~

Build once for each destination that needs a fresh test product:

~~~sh
xcodebuild \
  -project "$EXAMPLE/ios/SDUIValidation.xcodeproj" \
  -scheme SDUIValidation \
  -destination "platform=iOS Simulator,id=$PHONE_SIM" \
  -derivedDataPath "$DERIVED" \
  build-for-testing

XCTESTRUN="$(find "$DERIVED/Build/Products" -name 'SDUIValidation_*.xctestrun' -print -quit)"
test -n "$XCTESTRUN"

xcodebuild \
  -xctestrun "$XCTESTRUN" \
  -destination "platform=iOS Simulator,id=$PHONE_SIM" \
  -parallel-testing-enabled NO \
  test-without-building
~~~

Replace $PHONE_SIM with $IPAD_SIM to run the same generated test bundle on
iPad. Use -only-testing:SDUIValidationUITests/SDUIValidationUITests/<test>
with the final command when diagnosing one test.

For a changed generated app, install the rebuilt app. If the UI-test source changed,
remove only its generated runner to avoid a stale test bundle. Do not erase or reset
the simulator:

~~~sh
xcrun simctl uninstall "$PHONE_SIM" dev.elysdui.gpui.validation.uitests.xctrunner || true
xcrun simctl install "$PHONE_SIM" \
  "$DERIVED/Build/Products/Debug-iphonesimulator/SDUIValidation.app"
~~~

## Launch modes

The host reads SDUI_VALIDATION_MODE. The UI tests set this environment for each
scenario. For a direct launch after installation:

~~~sh
SIMCTL_CHILD_SDUI_VALIDATION_MODE=profile \
xcrun simctl launch --terminate-running-process "$PHONE_SIM" dev.elysdui.gpui.validation
~~~

Available modes:

| Mode | Purpose |
| --- | --- |
| profile | Native profile-v1 renderer and submitted request snapshot. |
| dashboard | Native dashboard renderer and registered tiles. |
| input-behavior | Focus traversal, constraints, hidden controls, and submitted fields. |
| file-picker | Native document picker selection and cancellation flow. |
| input-settings | UIKit input traits from SDUI_INPUT_PROPS and SDUI_INPUT_TYPE. |
| description-columns | DescriptionList with nested columns and no top-level items. |
| catalogue | Catalogue fixture rendering sequence. |
| catalogue-review | Paused fixture with its index, qualified name, and previous/next controls. |

For visual review, keep a named fixture on screen instead of advancing the catalogue.
The index is zero based; the visible counter is one based:

~~~sh
SIMCTL_CHILD_SDUI_VALIDATION_MODE=catalogue-review \
SIMCTL_CHILD_SDUI_FIXTURE_INDEX=929 \
xcrun simctl launch --terminate-running-process "$PHONE_SIM" dev.elysdui.gpui.validation
~~~

Use `SDUI_FIXTURE_NAME=finance/CandlestickChart` to select the first matching
qualified name. Previous/next stay paused. The Run audit button starts the full
sequence. Review normal and accessibility text sizes separately. Capturing a
fixture does not establish correct layout or every property combination.

For input-settings, pass JSON only through SDUI_INPUT_PROPS. For example:

~~~sh
xcrun simctl launch --terminate "$PHONE_SIM" dev.elysdui.gpui.validation \
  SDUI_VALIDATION_MODE=input-settings \
  SDUI_INPUT_PROPS='{"autocomplete":"one-time-code"}'
~~~

## Batch guidance

The MCP session can lose its default state during long jobs. Its RPC limit is
300 seconds. Use the explicit CLI and the generated xctestrun for long phone or
iPad batches. Keep result bundles and logs outside this source folder.

Current test outcomes and verification limits are in [RESULTS.md](RESULTS.md).

### Native component fast path

Build the validation app and UI tests once for the simulator architecture
(`ARCHS=arm64 ONLY_ACTIVE_ARCH=YES` on Apple Silicon). Use two dedicated,
booted portrait simulators and a fresh output directory. Install Pillow
in the Python environment used by this runner.

```sh
python3 rapid_native.py "$PRODUCTS/Debug-iphonesimulator/SDUIValidation.app" \
    "$OUTPUT" "$PHONE_UDID" "$PAD_UDID" --actions
```

The runner checks the fixture inventory against the native contracts.
Each simulator loads the batch once. A capture requires the requested
component, a ready state and a matching marker in the actual screenshot.
Review each PNG with its JSON state. This check establishes frame identity.
It does not judge appearance. Use repeated `--case kit/Dot` and
`--case canvas/ToolLayer` arguments for a focused visual rerun.
The optional action suite always tests navigation, mentions, roving
focus and the price ladder. It checks event values and saves post-tap
screenshots in XCTest attachments. A skip fails the runner.
