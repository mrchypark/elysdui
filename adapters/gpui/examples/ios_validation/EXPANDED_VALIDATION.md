# Expanded validation ledger

Status: in progress. This is not a completed-validation verdict.

Accepted completion criterion (user confirmed): every screen, each setting value,
representative boundaries, and each behavior. Cross-property and environment
combinations are selected by risk. The complete Cartesian product below is an
inventory of the larger domain, not the agreed execution target.

The requested domain contains 1,361 component contracts and 2,181 catalogue
fixtures. Boolean and enum properties, including the absent state, produce
682,897 top-level property combinations. The two devices, 12 content sizes,
two appearances, two orientations, and both Reduce Motion states produce 192
environment combinations. Their product is 131,116,224 candidate cases before
nested properties, arbitrary values, interaction sequences, and timing variations.
Strings, numbers, arrays, and interaction sequences are not a finite domain.

`risk_matrix_plan.py` describes the accepted execution target.
`matrix_plan.py` retains the complete finite Cartesian domain in bounded
batches. It keeps component properties separate from environment settings and
does not silently replace the domain with pairwise sampling. Recursive schema
descriptions identify value boundaries and remaining unbounded domains. The
generated local plan is `evidence/full-matrix-plan.json`.

## Evidence levels

| State | Meaning |
| --- | --- |
| planned | The case is listed but has not run. |
| recorded_pending_frame_extraction | A native video interval is recorded. |
| captured_pending_identity_and_visual_review | A frame exists; its fixture identity and layout still need review. |
| identity verified | The exact command pixel marker matches; OCR is a secondary counter check. This does not pass layout. |
| captured_pending_visual_review | Capture succeeded; a separate visual verdict remains required. |
| capture_failed | No passing evidence; inspect the recorded error. |

Videos and frame timestamps are retained. Build 20 exposed a timing race: some
extracted frames belonged to the next fixture. Those batches were rejected by
identity checks and are not visual passes. The updated host paints an exact
64-bit command marker into the frame. Native frame extraction must match that
marker, including separate scroll-page commands; timing alone is insufficient. Native command acknowledgement requires
the exact command sequence, fixture index, rendered frames, actual viewport
orientation, actual theme, actual font scale, and requested system Reduce Motion
state. Tall content is captured with overlapping scroll pages through the bottom.
These checks prevent stale or mismatched captures. They do not establish correct
text layout or complete behavior.

## Current runs

- Build 23b passed 94 Rust tests with 0 failures. The generated property matrix
  was the one explicitly ignored test and runs separately. Evidence:
  `evidence/rust-regression23b.{json,log}`.
- The accepted risk plan has 96,043 cases. Revision 3 applies recursive schema
  constraints, identifier formats, and union alternatives. Its source and case
  hashes are in `evidence/accepted-risk-inventory-v3.json`. Planned cases are
  not counted as executed.
- Risk run 23c reproduced a real single-point Sparkline panic. The Ely renderer
  now accepts empty series and paints a single-point series. A focused regression
  covers empty, singleton, and flat two-point series.
- Risk run 24 passed that point and then reproduced a ButtonGroup panic when
  top-level items were absent and the valid group-only configuration remained.
  The failure is not a passing case; repair and rerun remain required.
- Build 22 iPad baseline capture runs under `evidence/matrix22-baseline-ipad/`.
  Exact 64-bit frame markers establish identity. Separate visual ledgers record
  inspected frames; unreviewed captures remain pending. A runner compatibility
  regression stopped one batch at 640; the failed attempt is retained and a fresh
  attempt resumes the same range after repair.
- The maximum-content-size dark iPad probe has 9 marker-verified frames. The
  contact-sheet review found no visible overlap in those frames. This limited
  result does not establish full-text access or behavior.
- Dashboard cards and handles are painted in the native landscape scene, but
  XCTest could not find the handle accessibility elements. An opt-in GPUI tree
  diagnostic is included in build 24 to locate the failure. No backend fix has
  been guessed or counted as verified.
- Concurrent external commits advanced HEAD to `0e0d863` during this work.
  Contract bodies and fixture payloads remain identical to `795f94c`; the
  manifest source hash changed, and the latest commit changes basic aliases in
  the GPUI renderer. Native build 22 evidence therefore remains historical for
  affected aliases and requires a final-candidate rerun.

## Candidate 27 source isolation

Concurrent commits changed 16 more contracts during candidate 26 compilation.
Candidate 27 therefore uses a detached local worktree at
`elysdui-validation-20261203`, based on
`08db56b`, with the current GPUI changes overlaid. Generated target files and
capture evidence are symlinked to the original workspace. Source files remain
separate. `evidence/candidate27-snapshot.json` records their hashes.
The revised risk inventory has 96,086 cases and is recorded in
`evidence/accepted-risk-inventory-v4.json`. This inventory remains planned until
individual execution records establish results.

The native settings/orientation coordination helpers skip ordinary test runs.
For an explicit capture session, copy the generated xctestrun beside its original
and set `SDUI_MATRIX_CAPTURE=1` in the `SDUIValidationUITests.EnvironmentVariables`
dictionary. Candidate 27's prepared file is
`target/ios-xcode/Build/Products/SDUIValidation_MatrixCapture27.xctestrun`.
Select one helper with `-only-testing`; do not run the helper group blindly.
Restore portrait and disable Reduce Motion after the coordinated capture session.

## Reproduce capture and planning

Build and install the validation app using the example README first. Compile the
native header recognizer:

```sh
swiftc verify_frames.swift -o /tmp/ely-verify-frames
swiftc extract_frames.swift -o /tmp/ely-extract-frames
/tmp/ely-extract-frames --self-test
python3 -m unittest test_matrix_plan.py test_capture_matrix.py -v
python3 matrix_plan.py ../../../gohtmx/catalogue_manifest.json.gz > evidence/full-matrix-plan.json
python3 run_baseline_matrix.py \
  --device 5CA6AE61-7D53-43F7-A513-B65D3A5FCB27 \
  --output evidence/matrix20-baseline-iphone \
  --header-ocr /tmp/ely-verify-frames \
  --frame-extractor /tmp/ely-extract-frames
```

For a specific configuration, use `capture_matrix.py --help`. Its video mode
preserves the recording and extracts native frames after each batch. Check actual
system Reduce Motion before starting. A mismatched requested value is a failure.
Capture stops below 2 GiB free rather than consuming the remaining disk.
System content size and appearance are restored in the finalization path. The
command-controlled host is terminated after collection to avoid rendering while
frames are extracted. Manual paused review does not enable the command loop.

## Required work before a complete verdict

- Finish and visually review every intended capture; capture counts alone do not
  close this item.
- Execute every case in the accepted per-setting/boundary/behavior plan and the
  named high-risk combinations. The original Cartesian inventory is not counted
  as an execution requirement after the user's explicit scope clarification.
- Assert exact state, event, request, focus, and geometry results for each
  supported interaction. Blind clicks do not close behavior gaps.
- Verify physical camera capture and hardware-specific behavior on real hardware.
- Record remaining unsupported behavior and failed cases as gaps, never passes.

## Candidate 28–29 follow-up (2026-12-03, in progress)

- Baseline capture completed on both devices: 2,181 fixtures each; 2,231 iPad
  pages and 2,333 iPhone pages. Exact identity is verified. Separate visual
  ledgers remain incomplete and do not prove all behavior.
- Native full28 ran 32 tests per device: 29 passed, two skipped, and one failed
  because the Dashboard test expected one tile while the fixture now has two.
  The corrected assertion passed on both devices in dashboard-count29. Camera
  completion remains a hardware gap. The largest-font precondition skip was
  separately rerun with the actual maximum OS font: both devices passed.
- Focused native28 verified actual touch Dashboard move and resize on both
  devices and initial-choice form submission. The phone also verified narrow
  Dashboard layout without grips; the iPad skipped that narrow-only test.
- Accepted risk inventory v4 contains 96,086 cases. Run28 rendered or rejected
  68,017 cases before an empty TreeSelect panic. A repaired exploratory tail
  reached disabled native WindowControls and empty Typewriter animation defects.
  These partial runs are failure evidence, not a completed matrix.
- Earlier virtual-width results are invalid as environment evidence:
  TestWindow.resize did not invoke the GPUI resize callback. Current tests use
  simulate_resize and assert the actual viewport for every generated case.
- Lossless native28 screenshots confirmed a narrow editor SettingsEditor layout
  defect: property descriptions wrapped one character per line and controls
  extended beyond the viewport. Shared responsive layout repair and final native
  recapture are pending. The same layout underlies several editor aliases.
- Gallery baseline lossless native28 shows all six real source images with
  media_pending=0 and no media errors. This does not pass all Gallery variants.
- Source is isolated at detached HEAD 08db56b in the validation worktree, with
  bounded working changes overlaid. The original user worktree remains intact.

Pending: final source freeze and provenance; full accepted generated rerun;
focused exact behavior regressions; affected native recaptures and visual review;
remaining baseline visual review; per-feature interaction gaps and hardware-only
checks. No complete-validation verdict is issued.
