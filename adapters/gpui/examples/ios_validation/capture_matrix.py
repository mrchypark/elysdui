#!/usr/bin/env python3
"""Capture stable, paused native fixtures. Captures require separate visual review."""
import argparse
import gzip
import hashlib
import json
import math
import os
import signal
from pathlib import Path
import shutil
import subprocess
import sys
import time

BUNDLE = "dev.elysdui.gpui.validation"
HERE = Path(__file__).resolve().parent
SIZE_POINTS = dict(zip([
    "extra-small", "small", "medium", "large", "extra-large", "extra-extra-large",
    "extra-extra-extra-large", "accessibility-medium", "accessibility-large",
    "accessibility-extra-large", "accessibility-extra-extra-large",
    "accessibility-extra-extra-extra-large"], [14, 15, 16, 17, 19, 21, 23, 28, 33, 40, 47, 53]))
TRANSITION_SETTLE_SECONDS = 0.35


def sim(*args, env=None):
    return subprocess.run(["xcrun", "simctl", *args], env=env, text=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True, timeout=120).stdout.strip()


def indices(text, count):
    result = []
    for part in text.split(","):
        if ":" in part:
            start, end = part.split(":", 1)
            result.extend(range(int(start or 0), int(end or count)))
        else:
            result.append(int(part))
    if any(i < 0 or i >= count for i in result):
        raise ValueError("fixture index outside catalogue")
    return list(dict.fromkeys(result))


def risk_cases(path, offset, limit, fixtures):
    if offset < 0 or limit < 1:
        raise ValueError("risk case offset must be nonnegative and limit positive")
    opener = gzip.open if path.suffix == ".gz" else open
    emitted = 0
    records = 0
    with opener(path, "rt", encoding="utf-8") as source:
        for line_number, line in enumerate(source, 1):
            if not line.strip():
                continue
            records += 1
            if records <= offset:
                continue
            try:
                case = json.loads(line)
            except ValueError as error:
                raise ValueError(f"invalid risk JSONL at line {line_number}") from error
            required = ("stableId", "contract", "baselineFixtureIndex", "actualProps",
                        "expectedOracleCategory", "environment")
            if any(key not in case for key in required):
                raise ValueError(f"risk case line {line_number} lacks required fields")
            index = case["baselineFixtureIndex"]
            if (not isinstance(index, int) or isinstance(index, bool)
                    or index < 0 or index >= len(fixtures)):
                raise ValueError(f"risk case line {line_number} has an invalid baselineFixtureIndex")
            if fixtures[index].get("name") != case["contract"]:
                raise ValueError(f"risk case line {line_number} contract does not match fixture {index}")
            if not isinstance(case["stableId"], str) or not case["stableId"]:
                raise ValueError(f"risk case line {line_number} has an invalid stableId")
            if not isinstance(case["actualProps"], dict) or not isinstance(case["environment"], dict):
                raise ValueError(f"risk case line {line_number} has invalid props or environment")
            yield case
            emitted += 1
            if emitted == limit:
                return


def case_configuration(args, environment):
    size = environment.get("font", args.size)
    appearance = environment.get("appearance", args.appearance)
    motion = environment.get("reduceMotion")
    width = environment.get("width", "default")
    if size not in SIZE_POINTS or appearance not in ("light", "dark") or not isinstance(motion, bool):
        raise ValueError("risk case environment has invalid font, appearance, or reduceMotion")
    if width not in ("default", "narrow", "wide"):
        raise ValueError("risk case environment has an invalid width")
    if width != "default" and width != args.width_class:
        raise RuntimeError("risk case width does not match --width-class for the current device")
    configuration = {"size": size, "appearance": appearance, "orientation": args.orientation,
                     "expected_reduced_motion": "on" if motion else "off", "width_class": width}
    if getattr(args, "orientation_mode", "device") == "app-requested":
        configuration["orientation_mode"] = "app-requested"
    return configuration


def review_outcome(state, expect_reject):
    if "review_error" not in state:
        raise RuntimeError("native host lacks the review_error protocol required for risk cases")
    review_error = state["review_error"]
    if expect_reject:
        return isinstance(review_error, str) and bool(review_error)
    if review_error is not None:
        raise RuntimeError(f"unexpected native rejection: {review_error}")
    return True


def validate_state_configuration(state, configuration):
    if configuration.get("orientation_mode") == "app-requested":
        geometry = state.get("ios_geometry", {})
        if geometry.get("requested_orientation") != configuration["orientation"]:
            raise RuntimeError("native host has not requested the selected scene orientation")
        if geometry.get("request_error") is not None:
            raise RuntimeError(f"UIKit denied scene geometry: {geometry['request_error']}")
        viewport = state.get("viewport", {})
        if any(abs(geometry.get("root_" + axis, 0) - viewport.get(axis, -1)) > 1 for axis in ["width", "height"]):
            raise RuntimeError("GPUI viewport differs from native root geometry")
    if abs(state.get("font_scale", 0) - SIZE_POINTS[configuration["size"]] / 17) > 0.001:
        raise RuntimeError("actual font scale differs from requested size")
    if state.get("theme") != configuration["appearance"]:
        raise RuntimeError("actual theme differs from requested theme")
    width_class = configuration.get("width_class", "default")
    width = state.get("viewport", {}).get("width")
    if width_class == "narrow" and (not isinstance(width, (int, float)) or width >= 560):
        raise RuntimeError("actual viewport is not narrow (<560 points)")
    if width_class == "wide" and (not isinstance(width, (int, float)) or width < 560):
        raise RuntimeError("actual viewport is not wide (>=560 points)")
    if configuration["expected_reduced_motion"]:
        expected = configuration["expected_reduced_motion"] == "on"
        if state.get("system_reduce_motion") != expected or state.get("reduced_motion") != expected:
            raise RuntimeError("actual system or renderer Reduce Motion differs")


def preferences_applied(state, configuration):
    try:
        validate_state_configuration(state, configuration)
    except RuntimeError:
        return False
    return True


def transition_signature(state):
    viewport = state.get("viewport", {})
    return (state.get("theme"), state.get("font_scale"),
            state.get("system_reduce_motion"), state.get("reduced_motion"),
            state.get("capture_marker"), state.get("fixture_index"),
            viewport.get("width"), viewport.get("height"))


def transition_stable(first, second, configuration, sequence, index, orientation):
    return (settled(first, sequence, index, orientation)
            and settled(second, sequence, index, orientation)
            and preferences_applied(first, configuration)
            and preferences_applied(second, configuration)
            and transition_signature(first) == transition_signature(second))


def settled(state, sequence, index, orientation):
    viewport = state.get("viewport", {})
    width, height = viewport.get("width", 0), viewport.get("height", 0)
    return (state.get("mode") == "catalogue-review"
            and state.get("review_sequence") == sequence
            and state.get("review_ready") is True
            and state.get("media_pending", 0) == 0
            and state.get("fixture_index") == index
            and width > 0 and height > 0
            and ((width > height) == (orientation == "landscape")))


def verify_build_identity(state, expected):
    if expected and state.get("build_id") != expected:
        raise RuntimeError(f"Expected native build {expected}, got {state.get('build_id')!r}")


def page_offsets(maximum, height):
    if not math.isfinite(maximum) or not math.isfinite(height):
        raise ValueError("nonfinite scroll geometry")
    if maximum <= 0:
        return [0.0]
    if height <= 0:
        raise ValueError("scroll viewport has no height")
    stride = max(height * 0.8, 1)
    result = [0.0]
    while result[-1] < maximum:
        result.append(min(result[-1] + stride, maximum))
    return result


def verify_marker_records(pages, records):
    expected = {page["name"]: page["state"]["capture_marker"] for page in pages}
    actual = {row["name"]: row.get("capture_marker") for row in records}
    if len(records) != len(pages) or actual != expected:
        raise RuntimeError("native frame markers differ from the exact requested pages")


def extract_recording(output, recorded, frame_extractor, expected_build_id=None):
    for row in recorded:
        for state in row.get("page_states", []):
            verify_build_identity(state, expected_build_id)
    pages = [{"mark": mark, "name": name, "state": state}
             for row in recorded for mark, name, state in zip(row["video_marks"], row["screens"], row["page_states"])]
    page_list = output / "requested-pages.json"
    page_list.write_text(json.dumps(pages))
    extraction = subprocess.run([str(frame_extractor), str(output / "capture.mov"), str(page_list), str(output)], capture_output=True, text=True)
    (output / "marker-extraction.log").write_text(extraction.stderr)
    (output / "marker-verification.jsonl").write_text(extraction.stdout)
    if extraction.returncode:
        raise RuntimeError("native marker-based extraction failed; retained recording and diagnostics")
    verify_marker_records(pages, list(map(json.loads, extraction.stdout.splitlines())))
    with (output / "captures.jsonl").open("a") as journal:
        for row in recorded:
            row["sha256"] = [hashlib.sha256((output / name).read_bytes()).hexdigest() for name in row["screens"]]
            row["page_marker_verified"] = True
            row["status"] = "captured_pending_identity_and_visual_review"
            journal.write(json.dumps(row) + "\n")
    print(f"Extracted {len(pages)} frames with exact pixel markers; visual review remains required.", flush=True)



def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--device", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--indices", default="0:")
    parser.add_argument("--risk-cases", type=Path, help="JSONL or JSONL.gz emitted by risk_matrix_plan")
    parser.add_argument("--offset", type=int, default=0, help="zero-based JSONL record offset for --risk-cases")
    parser.add_argument("--limit", type=int, help="maximum JSONL records for --risk-cases")
    parser.add_argument("--width-class", choices=["narrow", "wide"], help="the current --device width for risk cases")
    parser.add_argument("--size", choices=SIZE_POINTS, default="large")
    parser.add_argument("--appearance", choices=["light", "dark"], default="light")
    parser.add_argument("--expected-build-id", help="Reject captures and resume records from a different native build")
    parser.add_argument("--orientation", choices=["portrait", "landscape"], default="portrait")
    parser.add_argument("--orientation-mode", choices=["device", "app-requested"], default="device", help="Record device rotation or an explicit public UIKit scene request separately")
    parser.add_argument("--expected-reduced-motion", choices=["on", "off"])
    parser.add_argument("--ocr", type=Path)
    parser.add_argument("--extract-only", action="store_true", help="Recover frame extraction from a retained recording")
    parser.add_argument("--frame-extractor", type=Path)
    parser.add_argument("--record-video", action="store_true", help="Record stable page intervals and extract their frames after the batch")
    args = parser.parse_args()
    if (args.output.parent / "PAUSE_REQUESTED").exists() and not args.extract_only:
        raise RuntimeError("capture paused at batch boundary for host update")
    if (args.record_video or args.extract_only) and not args.frame_extractor:
        parser.error("--frame-extractor is required for exact native video frame identity")
    fixtures = json.load(gzip.open(HERE / "../../../gohtmx/testdata/catalogue_fixtures.json.gz", "rt"))
    if isinstance(fixtures, dict):
        fixtures = fixtures["fixtures"]
    if args.risk_cases:
        if args.indices != "0:" or args.limit is None:
            parser.error("--risk-cases requires --limit and cannot be combined with --indices")
        selected = risk_cases(args.risk_cases, args.offset, args.limit, fixtures)
    else:
        if args.offset or args.limit is not None or args.width_class:
            parser.error("--offset, --limit, and --width-class require --risk-cases")
        selected = indices(args.indices, len(fixtures))
    args.output.mkdir(parents=True, exist_ok=True)
    configuration = {"device": args.device, "size": args.size, "appearance": args.appearance,
                     "orientation": args.orientation, "expected_reduced_motion": args.expected_reduced_motion}
    if args.orientation_mode == "app-requested":
        configuration["orientation_mode"] = "app-requested"
    if args.risk_cases:
        configuration.update({"risk_cases": str(args.risk_cases), "offset": args.offset, "limit": args.limit,
                              "width_class": args.width_class})
    config_path = args.output / "configuration.json"
    if config_path.exists() and json.loads(config_path.read_text()) != configuration:
        raise ValueError("output directory belongs to another configuration")
    config_path.write_text(json.dumps(configuration, indent=2))
    if args.extract_only:
        rows = {}
        for line in (args.output / "captures.jsonl").read_text().splitlines():
            row = json.loads(line)
            rows[row.get("stableId", row["fixture_index"])] = row
        recorded = [row for row in rows.values() if row["status"] == "recorded_pending_frame_extraction"]
        if not recorded:
            raise RuntimeError("no recorded pages await extraction")
        extract_recording(args.output, recorded, args.frame_extractor, args.expected_build_id)
        return
    documents = Path(sim("get_app_container", args.device, BUNDLE, "data")) / "Documents"
    command = documents / "review-command.json"
    command.unlink(missing_ok=True)
    original = {key: sim("ui", args.device, key) for key in ["content_size", "appearance"]}
    (args.output / "original-settings.json").write_text(json.dumps(original, indent=2))
    completed = set()
    journal = args.output / "captures.jsonl"
    if journal.exists():
        for line in journal.read_text().splitlines():
            row = json.loads(line)
            verify_build_identity(row.get("state", {}), args.expected_build_id)
            key = row.get("stableId", row["fixture_index"])
            if row.get("status") == "expected_rejected" or (
                    row.get("status") == "captured_pending_visual_review"
                    and all((args.output / p).exists() for p in row["screens"])):
                completed.add(key)
    sequence = time.time_ns()
    recorder = None
    video_started = None
    recorded = []

    def request(index, configuration, props=None, expect_reject=False, require_review_error=False,
                offset=0.0, stabilize_transition=False):
        nonlocal sequence
        sequence += 1
        data = {"sequence": sequence, "fixture_index": index, "scroll_y": offset}
        if props is not None:
            data["props"] = props
        temp = command.with_suffix(".tmp")
        temp.write_text(json.dumps(data))
        temp.replace(command)
        deadline = time.monotonic() + 20
        transition_state = None
        while time.monotonic() < deadline:
            try:
                state = json.loads((documents / "state.json").read_text())
            except (OSError, ValueError):
                state = {}
            if settled(state, sequence, index, configuration["orientation"]):
                verify_build_identity(state, args.expected_build_id)
                if args.record_video and not expect_reject and not state.get("capture_marker_bounds"):
                    time.sleep(0.02)
                    continue
                if not preferences_applied(state, configuration):
                    time.sleep(0.02)
                    continue
                if require_review_error and not review_outcome(state, expect_reject):
                    time.sleep(0.02)
                    continue
                if expect_reject:
                    return state
                if state.get("error"):
                    raise RuntimeError(state["error"])
                if stabilize_transition:
                    if transition_state is None:
                        transition_state = state
                        time.sleep(TRANSITION_SETTLE_SECONDS)
                        continue
                    if not transition_stable(transition_state, state, configuration, sequence,
                                             index, configuration["orientation"]):
                        transition_state = state
                        time.sleep(0.02)
                        continue
                time.sleep(0.05)
                return state
            time.sleep(0.02)
        raise TimeoutError(f"fixture {index} did not settle for command {sequence}")

    try:
        sim("ui", args.device, "content_size", args.size)
        sim("ui", args.device, "appearance", args.appearance)
        subprocess.run(["xcrun", "simctl", "terminate", args.device, BUNDLE], capture_output=True, timeout=30)
        environment = dict(os.environ, SIMCTL_CHILD_SDUI_VALIDATION_MODE="catalogue-review", SIMCTL_CHILD_SDUI_REVIEW_CONTROL="1")
        environment.pop("SIMCTL_CHILD_SDUI_VALIDATION_ORIENTATION", None)
        if args.orientation_mode == "app-requested":
            environment["SIMCTL_CHILD_SDUI_VALIDATION_ORIENTATION"] = args.orientation
        sim("launch", args.device, BUNDLE, env=environment)
        if args.record_video:
            recorder = subprocess.Popen(["xcrun", "simctl", "io", args.device, "recordVideo", "--codec=h264", str(args.output / "capture.mov")], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
            while True:
                message = recorder.stderr.readline()
                if "Recording started" in message:
                    video_started = time.monotonic()
                    break
                if not message and recorder.poll() is not None:
                    raise RuntimeError("native video recorder did not start")
        with journal.open("a") as output:
            failures = 0
            consecutive_failures = 0
            active_configuration = None
            for selection in selected:
                case = selection if args.risk_cases else None
                index = case["baselineFixtureIndex"] if case else selection
                key = case["stableId"] if case else index
                if key in completed:
                    continue
                if shutil.disk_usage(args.output).free < 2 * 1024**3:
                    raise RuntimeError("less than 2 GiB free; stopped before exhausting disk")
                case_configuration_value = case_configuration(args, case["environment"]) if case else {"size": args.size, "appearance": args.appearance, "orientation": args.orientation, "expected_reduced_motion": args.expected_reduced_motion, "width_class": "default"}
                if args.orientation_mode == "app-requested":
                    case_configuration_value["orientation_mode"] = "app-requested"
                row = {"fixture_index": index, "fixture_name": fixtures[index]["name"], "configuration": case_configuration_value, "screens": [], "sha256": []}
                if case:
                    row.update({key: case[key] for key in ("stableId", "contract", "actualProps", "expectedOracleCategory", "environment")})
                try:
                    configuration_changed = active_configuration != (case_configuration_value["size"], case_configuration_value["appearance"])
                    if configuration_changed:
                        sim("ui", args.device, "content_size", case_configuration_value["size"])
                        sim("ui", args.device, "appearance", case_configuration_value["appearance"])
                        active_configuration = (case_configuration_value["size"], case_configuration_value["appearance"])
                    expect_reject = case and case["expectedOracleCategory"] == "reject"
                    # Also stabilize the initial configuration: it follows process launch and can
                    # still be composited while the first requested case becomes review-ready.
                    state = request(index, case_configuration_value, case["actualProps"] if case else None,
                                    expect_reject, case is not None,
                                    stabilize_transition=configuration_changed)
                    if expect_reject:
                        row.update({"state": state, "review_error": state["review_error"], "status": "expected_rejected"})
                        consecutive_failures = 0
                        output.write(json.dumps(row) + "\n")
                        output.flush()
                        print(json.dumps({k: row[k] for k in ["fixture_index", "fixture_name", "status"]}), flush=True)
                        continue
                    scroll = state["scroll"]
                    for page, offset in enumerate(page_offsets(scroll["max_y"], scroll["height"])):
                        state = request(index, case_configuration_value, case["actualProps"] if case else None, False, case is not None, offset)
                        row.setdefault("page_states", []).append(state)
                        name = f"{index:04d}{'-' + case['stableId'] if case else ''}-page-{page:03d}.png"
                        if recorder is not None:
                            if recorder.poll() is not None:
                                raise RuntimeError("native video recorder stopped unexpectedly")
                            mark = time.monotonic() - video_started + 0.12
                            row.setdefault("video_marks", []).append(mark)
                            time.sleep(0.3)
                        else:
                            sim("io", args.device, "screenshot", str(args.output / name))
                        row["screens"].append(name)
                        if recorder is None:
                            row["sha256"].append(hashlib.sha256((args.output / name).read_bytes()).hexdigest())
                        if args.ocr and recorder is None:
                            raw = subprocess.check_output([str(args.ocr), str(args.output / name)], text=True)
                            (args.output / name).with_suffix(".ocr.json").write_text(raw)
                    row["state"] = state
                    row["status"] = "recorded_pending_frame_extraction" if recorder else "captured_pending_visual_review"
                    if recorder:
                        recorded.append(row)
                    consecutive_failures = 0
                except (OSError, RuntimeError, subprocess.SubprocessError) as error:
                    row["status"] = "capture_failed"
                    row["error"] = str(error)
                    failures += 1
                    consecutive_failures += 1
                output.write(json.dumps(row) + "\n")
                output.flush()
                print(json.dumps({k: row[k] for k in ["fixture_index", "fixture_name", "status"]}), flush=True)
                if consecutive_failures >= 3:
                    raise RuntimeError("three consecutive capture failures; inspect journal before continuing")
            if failures:
                raise RuntimeError(f"{failures} fixtures failed capture; inspect journal")
    finally:
        original_error = sys.exception()
        cleanup_errors = []
        if recorder is not None:
            try:
                recorder.send_signal(signal.SIGINT)
                recorder.wait(timeout=30)
            except (OSError, subprocess.SubprocessError) as error:
                cleanup_errors.append(str(error))
        # Restore both OS settings even if the simulator cannot terminate the app.
        cleanup = [
            lambda: subprocess.run(["xcrun", "simctl", "terminate", args.device, BUNDLE], capture_output=True, timeout=30),
            lambda: sim("ui", args.device, "content_size", original["content_size"]),
            lambda: sim("ui", args.device, "appearance", original["appearance"]),
        ]
        for action in cleanup:
            try:
                action()
            except (OSError, subprocess.SubprocessError) as error:
                cleanup_errors.append(str(error))
        if cleanup_errors:
            print(json.dumps({"cleanup_errors": cleanup_errors}), file=sys.stderr, flush=True)
            if original_error is None:
                raise RuntimeError("capture cleanup failed; inspect cleanup_errors and restore OS settings")
    if recorded:
        extract_recording(args.output, recorded, args.frame_extractor, args.expected_build_id)

if __name__ == "__main__":
    main()
