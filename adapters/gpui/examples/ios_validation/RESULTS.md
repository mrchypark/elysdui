# iOS SDUI renderer fixes and verification

Date: 2026-12-03. Final source and native catalogue candidate: build 19.

A follow-up request for all settings and behaviors is now in progress. See
[EXPANDED_VALIDATION.md](EXPANDED_VALIDATION.md) for the finite-domain inventory,
active capture batches, and explicit pending work. The completed results below
remain a build 19 baseline; they are not an exhaustive-validation verdict.

The confirmed Candlestick readout overlap and Callout title clipping are fixed.
Paused screenshots on iPhone and iPad show the corrected text placement at the
standard Large size and the largest accessibility size (font scale 3.1176472).
This closes those reproduced defects. It does not establish that every catalogue
fixture or property combination is visually correct.

The final Rust suite passes 82 tests. Earlier input, form, keyboard, picker, and
Select fixes remain in the candidate. Detailed functional results below identify
which tests were carried forward rather than rerun.

## Results

| Check | iPhone 17 Pro | iPad Air 11 M2 |
| --- | --- | --- |
| iOS runtime | 26.2 | 26.2 |
| Final catalogue render smoke | 2,181/2,181 | 2,181/2,181 |
| Catalogue semantic checks | 10/10 | 10/10 |
| Detailed functional baseline (build 13) | 24 passed, 0 failed, 1 skipped | 24 passed, 0 failed, 1 skipped |
| Build 19 columns-only DescriptionList | 1 passed | 1 passed |
| Paused previous/next review (build 18) | 1 passed | 1 passed |
| Paused visual captures (build 18) | 6 standard + 7 largest size | 6 standard + 7 largest size |
| Physical camera capture completion | Skipped | Skipped |

The detailed functional baseline totals combine the full v6 run with focused v7 and v8 rechecks.
They are **not one clean 25-test execution**. Each v6 run had 19 passes, three
failures, and one skip. Subsequent runs resolve those failures and add two tests.
Unchanged cases are carried forward. Final build 19 reruns the complete
native catalogue smoke. The visual fixes were checked in build 18; build 19 adds
the separate DescriptionList columns path and its native fixture. Chart, Callout,
and typography source are unchanged between these builds. See `evidence/native-latest-results.json` for the latest
result and source run for every test.

The input property ledger lists the exact 41-property union of `forms/Input`
and `basic/input`: `../../tests/ios_validation_matrix.json`. It distinguishes
source coverage from native assertions. Properties without a separate native
variation test remain marked accordingly.

## Text overlap and paused visual review

- CandlestickChart previously positioned its caption and OHLC readout over the
  plotted candles. The readout now takes normal layout space above the plot and
  wraps within the available width. Last-price pills stay inside the plot.
- Callout titles previously extended beyond the right edge at the largest text
  size. A constrained title column now wraps beside the fixed icon. The body
  follows the full wrapped title height.
- Typography components now consume the contract's `value`. Heading also honors
  declared heading levels. Earlier fallback text and blank Paragraphs are fixed.
- DescriptionList now renders nested `columns[].items` when top-level items are
  absent. Column layouts use Ely list modes and wrapped groups. Existing nonempty
  top-level items retain precedence. Both devices expose Owner: Ada and
  Status: Ready through the real native renderer.
- `catalogue-review` pauses on a zero-based fixture index or qualified name.
  Previous/next remain paused; Run audit resumes the full render sequence. The
  displayed fixture counter is one based. README includes a reproducible command.

Regression tests measure actual GPUI layout bounds for long Candlestick readouts
at phone/wide widths and Callout at normal/large rem sizes. Native screenshots
confirm the reproduced chart and Callout defects at both system text sizes.
Heading and Paragraph screenshots also confirm actual contract text. The 26
post-fix screenshots are sample coverage, not a manual review of all 2,181 fixtures.
At maximum text size, tall content requires vertical scrolling.

The earlier suspected table offset was disproven by original-pixel OCR and layout
coordinates. It was a screenshot interpretation error; no observer or table
positioning workaround was added. Capture-only success does not pass layout.

## Fixed behavior

- Form validation preserves draft values, shows a validation error, and blocks
  invalid actions. Valid edits can then submit. Standalone Return does not
  submit a nonexistent form. Structural errors and validation errors are separate.
- Required fields, UTF-16 length, supported patterns, number/date bounds and
  steps, email and URL checks use the runtime validation path.
- Text editing uses UTF-16 maximum lengths and keeps the input entity stable.
  Readonly and disabled inputs keep their own values.
- Native software Return now dispatches Enter. The actual keyboard moves focus
  forward and backward, and subsequent characters reach the correct input.
- Positive and negative tab indexes retain their intended focus behavior.
  Hidden controls do not paint; successful hidden values still submit.
- Generic radio inputs use Ely Radio controls. Clicking a peer clears the old
  selection, and only the selected value submits. Repeated taps retain selection.
- Input examples expand into independent controls. Referenced suggestions,
  sizing, and typed checkbox/date/file inputs have renderer paths.
- UIKit keyboard type, secure entry, capitalization, correction, spell checking,
  return hint, autocomplete, and keyboard suppression receive configuration.
  Concrete text-content-type accessors fix the native autofocus crash.
- Keyboard layout guides also track iPhone software keyboards. Bottom inputs
  remain above the keyboard and accept real key taps. Korean composition commits
  the expected Hangul text. Rotation and Home/resume preserve state.
- Select options expose accessibility labels, selected state, activation, and
  disabled state. Disabled options cannot change the selected value.
- Text inputs carry label, description, required/invalid metadata, role,
  identifier, and focus order. Full VoiceOver editing remains unverified.
- Native document import handles accept filters, cancellation, and multiple
  files. Both devices import two actual text files and confirm sandbox paths.
- Native photo selection returns an actual sandbox file. Camera UI cancellation
  preserves values. The camera source is checked before presentation.
- System Dynamic Type, light/dark appearance, and Reduce Motion reach the host.
  Reduce Motion is tested through Settings, the direct UIKit query, and the
  renderer value, for both enabled and disabled states.
- Real Profile controls produce the expected edited save request. The real
  Dashboard renderer paints its registered tile. Invalid host fixtures report
  load errors.

## Native interaction coverage

Tests use actual native keyboard taps, Korean jamo composition, touch scrolling,
choice activation, native pickers, and application lifecycle operations.
They assert resulting values and request fields. They do not inject editor values
or substitute placeholder Profile/Dashboard views.

Keyboard settings cover 14 combinations. Additional cases check username,
new password, one-time code, autocomplete off, and `inputMode=none`. Suppressed
keyboards must retain field focus and install the native suppression input view.

The validation app exposes two public text fixtures through Files for document
import tests. The photo test selects a public landscape asset bundled with the
simulator. No private user asset is required.

Several intermediate failures were test-driver defects: offscreen keyboard
previews, stale UI-test runners, the iOS 26 photo grid element type, and Settings
switch hit coordinates. The corrected tests use visible key geometry, current
runners, actual photo grid images, and verified switch values. XCTest text typing
cannot identify GPUI virtual editors as focused, so Return uses the visible
native keyboard button rather than `typeText`.

## Evidence

All paths below are relative to this example. Evidence is local and ignored by Git.

- `evidence/rust-regression-final.json` and `.log`: 82 passes, zero failures (build 19).
- `evidence/native-latest-results.json`: latest verdict for all 25 UI tests.
- `evidence/iphone-fixed-v6.log`, `ipad-fixed-v6.log`: full intermediate runs.
- `evidence/*-fixed-v7.log`, `*-fixed-v8.log`: focused rechecks.
- `evidence/*-fixed-v6-summary.json`, `*-fixed-v7-summary.json`,
  `*-fixed-v8-summary.json`: Xcode result summaries.
- `evidence/iphone-build19-catalogue.json`, `ipad-build19-catalogue.json`:
  final catalogue counts. Corresponding JSONL, state, and screenshots are saved.
- `evidence/*-build13-system-settings.json` and `*-build13-type-*.png`:
  final Dynamic Type and appearance checks.
- `evidence/visual-fixed18-{iphone,ipad}/named/`: six standard-size captures each.
- `evidence/visual-large-fixed18-{iphone,ipad}/named/`: seven maximum-size captures
  each, with original images and OCR sidecars. The system text size was restored
  to Large on both task devices after capture.
- `evidence/description-fixed19-{iphone,ipad}/`: actual columns-only screenshots.
- `evidence/*-visual-fixed18.log`, `*-visual-large-fixed18.log`, and
  `*-description-fixed19.log`: native test outcomes.
- `evidence/fixed-build-provenance.json`: build 19 source and executable SHA-256
  hashes. `build13-provenance.json` preserves the earlier functional snapshot.
- Xcode bundles: `../../target/ios-xcode/{iphone,ipad}-fixed-v{6,7,8}.xcresult`.

## Selected sources

The renderer uses the requested forks:

| Dependency | Selected commit |
| --- | --- |
| mrchypark/Ely-GPUI-Components | e883082d7e2f634ab1e5f94393b776d4b6822201 |
| mrchypark/gpui-mobile | 2b33739133b46112a550623d0fae06e3e85f835d |
| mrchypark/gpui-liveplot | 18d72239f3aeed69a482433c071f4018e7333de8 |

Ely and mobile fixes reside in sibling local checkouts. Reproducible patches are
in `patches/`; README.md explains how to apply them to the pinned commits.
Both patches pass a clean-HEAD apply check and a reverse check against the current
source. Nothing was pushed. `patch-native-map-gpui` was left unchanged.

## Remaining limits

- Visual review covers the named samples above. Exhaustive visual correctness of
  every fixture, text, orientation, and property combination is not established.

- The simulator presents camera UI but does not produce a captured frame.
  Photo/video/microphone capture and permission outcomes require real hardware.
- Full VoiceOver traversal, virtual text editing classification, touch selection,
  copy/paste, and hardware-keyboard operation are not established. GPUI virtual
  inputs appear as AXOther to XCTest. Passing Select accessibility does not pass
  all editable-control accessibility.
- Dashboard touch drag and resize are not verified. This run verifies registered
  tile rendering and Profile switch/save behavior.
- The pattern validator supports its common grammar. Unsupported JavaScript
  v-mode string sets and Unicode property syntax produce an explicit error.
  Full browser pattern parity is not implemented.
- Per-property native variations without dedicated assertions remain listed in
  the property ledger. Catalogue smoke is not a substitute for those assertions.
- Real HTTP transport, authentication, and persistence belong to the host.
  The Profile test checks the actual generated request, not a server round trip.

Build and test commands are in README.md. Use the final source hashes when
comparing another execution with this report.
