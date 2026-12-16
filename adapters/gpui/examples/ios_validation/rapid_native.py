"""Capture native fixtures in one app session per simulator. Requires Pillow."""
import argparse
import concurrent.futures
import copy
import json
import os
from pathlib import Path
import secrets
import time

from PIL import Image
from capture_matrix import settled, sim

ROOT = Path(__file__).resolve().parent
ACTION_TESTS = (
    "testNativeBatchEventValues", "testNativeMenuAndChart",
    "testNativeTouchMenu", "testNativeDatePicker", "testNativeCanvas",
    "testNativeDetailInteractions", "testNativeCanvasTools",
    "testNativeRaisedPriorityOrdersOverlappingLayers",
    "testSharedContainerChildrenRenderAndEmitFromNestedButton",
)
BUNDLE = "dev.elysdui.gpui.validation"


def has_marker(image, state, sequence):
    bounds = state["capture_marker_bounds"]
    viewport = state["viewport"]
    sx = image.width / viewport["width"]
    sy = image.height / viewport["height"]
    y = int((bounds["y"] + bounds["height"] / 2) * sy)
    word = 0
    for bit in range(64):
        x = int((bounds["x"] + (bit + .5) * bounds["width"] / 64) * sx)
        word = (word << 1) | (image.getpixel((x, y))[0] > 127)
    return word == sequence


def run_actions(device, app, output):
    """Enable the opt-in test only after the simulator has the fixture file."""
    import plistlib
    import subprocess
    products = app.resolve().parent.parent
    plans = list(products.glob("SDUIValidation_*.xctestrun"))
    if len(plans) != 1:
        raise RuntimeError(f"Expected one test plan, found {plans}")
    plan = plistlib.loads(plans[0].read_bytes())
    target = plan["SDUIValidationUITests"]
    target.setdefault("EnvironmentVariables", {})["SDUI_NATIVE_CASES"] = "1"
    # Keep __TESTROOT__ relative paths valid.
    path = products / f"native-{secrets.token_hex(8)}.xctestrun"
    log = output / device / "actions.log"
    try:
        path.write_bytes(plistlib.dumps(plan))
        with log.open("w") as stream:
            subprocess.run([
                "xcodebuild", "-xctestrun", str(path),
                "-destination", f"platform=iOS Simulator,id={device}",
                "-parallel-testing-enabled", "NO",
                "-collect-test-diagnostics", "never",
                *(f"-only-testing:SDUIValidationUITests/SDUIValidationUITests/{name}"
                  for name in ACTION_TESTS),
                "test-without-building",
            ], stdout=stream, stderr=subprocess.STDOUT, check=True, timeout=600)
        if not all(f"{method}]' passed" in log.read_text()
                   for method in ACTION_TESTS):
            raise RuntimeError(f"Missing passing test in {log}")
    finally:
        path.unlink(missing_ok=True)


def capture(device, app, output, selected, actions, variants=False):
    folder = output / device
    folder.mkdir(parents=True, exist_ok=False)
    cases = json.loads((ROOT / "native_cases.json").read_text())
    cases = [{"name": c["root"]["type"], "props": c["root"].get("props", {}), "children": c["root"].get("children", [])} for c in cases]
    contracts = json.loads((ROOT / "../../src/native_contracts.json").read_text())
    if sorted(c["name"] for c in cases) != sorted(c["name"] for c in contracts):
        raise ValueError("Fixture coverage differs from native contracts")
    if variants:
        defaults = {case["name"]: copy.deepcopy(case["props"]) for case in cases}
        for case in cases.copy():
            contract = next(c for c in contracts if c["name"] == case["name"])
            for key, spec in contract["properties"].items():
                current = case["props"].get(key)
                values = spec.get("enum", [])
                if spec["type"] == "boolean":
                    values = [True, False]
                elif spec["type"] in ("integer", "number"):
                    values = [spec[k] for k in ("min", "max") if k in spec]
                elif spec["type"] == "string" and not values:
                    values = {"now": ["2026-12-16T12:00:00Z"], "ranAt": ["2026-12-16T11:58:00Z"],
                              "value": ["search" if case["name"] == "navigation/BottomNavBar" else "2024-02-29"]}.get(key, ["가나다 • Validation"])
                elif spec["type"] == "array" and current:
                    values = [current[::-1]] if len(current) > 1 else []
                for value in values:
                    if value != current:
                        cases.append(dict(case, props={**case["props"], key: value}))

        def custom(name, props, group, role, expect=True):
            cases.append({"name": name, "props": props, "children": [], "comparison": {
                "group": group, "role": role, "expect_change": expect
            }})

        def variant(name, **changes):
            return {**copy.deepcopy(defaults[name]), **changes}

        point_figure = variant("finance/PointFigureChart", candles=[
            {"open": 10, "high": 12, "low": 9, "close": 11},
            {"open": 9, "high": 10, "low": 5, "close": 6},
        ], size=2)
        custom("finance/PointFigureChart", {**point_figure, "reversal": 3},
               "point-figure-reversal", "baseline")
        custom("finance/PointFigureChart", {**point_figure, "reversal": 8},
               "point-figure-reversal", "variant")

        chart = variant("charts/AdvancedChart")
        custom("charts/AdvancedChart", {**chart, "selectedX": 0},
               "advanced-selected-x", "baseline")
        custom("charts/AdvancedChart", {**chart, "selectedX": 2},
               "advanced-selected-x", "variant")

        custom("finance/DomLadder", variant("finance/DomLadder",
               bids=[{"price": 9.75, "size": 10}, {"price": 9.5, "size": 20}],
               asks=[{"price": 10.25, "size": 10}, {"price": 10.5, "size": 30}]),
               "dom-ladder-multi", "variant")

        two_turns = [
            {"role": "me", "label": "Me", "words": [
                {"text": "Hello", "startMs": 1000, "endMs": 1500}]},
            {"role": "other", "label": "Other", "words": [
                {"text": "World", "startMs": 1600, "endMs": 2000}]},
        ]
        custom("media/TranscriptView", variant("media/TranscriptView", turns=two_turns),
               "transcript-multi", "variant")

        flags = [
            {"key": "new-nav", "name": "New navigation", "description": "Use the updated navigation.", "on": True, "stage": "beta"},
            {"key": "compact-list", "name": "Denser lists with a longer caption", "description": "Fit more rows on small screens.", "on": False, "stage": "experimental"},
        ]
        custom("settings/FeatureFlags", variant("settings/FeatureFlags", items=flags),
               "flags-order", "baseline")
        custom("settings/FeatureFlags", variant("settings/FeatureFlags", items=list(reversed(flags))),
               "flags-order", "variant")

        custom("charts/GeoChart", variant("charts/GeoChart", points=[
            {"label": "Seoul", "lon": 127, "lat": 37, "value": 4},
            {"label": "New York", "lon": -74, "lat": 40, "value": 7},
        ]), "geo-multi-point", "variant")

        custom("charts/RidgelineChart", variant("charts/RidgelineChart", groups=[
            {"label": "A", "values": [4, 1, 3]},
            {"label": "B", "values": [1, 2, 3]},
        ]), "ridgeline-groups", "variant")

        custom("charts/ParallelSetsChart", variant("charts/ParallelSetsChart", ribbons=[
            {"path": ["x", "y"], "count": 3},
            {"path": ["y", "x"], "count": 7},
        ]), "parallel-ribbons", "variant")

        custom("charts/ContourChart", variant("charts/ContourChart", points=[
            {"x": 0, "y": 4}, {"x": 1, "y": 1}, {"x": 2, "y": 5},
        ]), "contour-values", "variant")

        custom("charts/HexbinChart", variant("charts/HexbinChart", points=[
            {"x": 0, "y": 0}, {"x": 5, "y": 5}, {"x": 10, "y": 2},
        ]), "hexbin-values", "variant")

        shapes = [
            {"key": "rect-1", "name": "Rectangle", "kind": "rect", "x": 45, "y": 45, "width": 110, "height": 68},
            {"key": "ellipse-1", "name": "Ellipse", "kind": "ellipse", "x": 175, "y": 45, "width": 80, "height": 55},
            {"key": "text-1", "name": "Label", "kind": "text", "x": 50, "y": 140, "width": 120, "height": 32},
            {"key": "note-1", "name": "Note", "kind": "note", "x": 190, "y": 130, "width": 90, "height": 80},
        ]
        custom("canvas/ToolLayer", variant("canvas/ToolLayer", shapes=shapes),
               "tool-layer-shapes", "variant")
    sim("bootstatus", device, "-b")
    sim("install", device, str(app))
    docs = Path(sim("get_app_container", device, BUNDLE, "data")) / "Documents"
    docs.mkdir(exist_ok=True)
    (docs / "native-cases.json").write_text(json.dumps(cases))
    command = docs / "review-command.json"
    previous = command.read_bytes() if command.exists() else None
    base = secrets.randbits(44) << 8
    try:
        launched = False
        for index, case in enumerate(cases):
            if selected and case["name"] not in selected:
                continue
            sequence = base + index + 1
            tmp = command.with_suffix(".tmp")
            tmp.write_text(json.dumps(dict(sequence=sequence, fixture_index=index)))
            tmp.replace(command)
            if not launched:
                env = dict(os.environ, SIMCTL_CHILD_SDUI_VALIDATION_MODE="catalogue-review",
                           SIMCTL_CHILD_SDUI_NATIVE_CASES="1", SIMCTL_CHILD_SDUI_REVIEW_CONTROL="1")
                sim("launch", "--terminate-running-process", device, BUNDLE, env=env)
            deadline = time.monotonic() + (45 if not launched else 12)
            launched = True
            path = folder / f"{index:02}.png"
            state = {}
            while time.monotonic() < deadline:
                time.sleep(.08)
                try:
                    state = json.loads((docs / "state.json").read_text())
                except (FileNotFoundError, json.JSONDecodeError):
                    continue
                if state.get("review_sequence") != sequence:
                    continue
                if state.get("error") or state.get("review_error"):
                    raise RuntimeError((case["name"], state.get("error"), state.get("review_error")))
                if not settled(state, sequence, index, "portrait") or state["fixture_name"] != case["name"]:
                    continue
                sim("io", device, "screenshot", str(path))
                with Image.open(path) as image:
                    if has_marker(image, state, sequence):
                        bounds = state["bounds"]["fixture"]
                        if case["name"] == "kit/CrossLine":
                            for axis in ("width", "height"):
                                if abs(bounds[axis] - case["props"][axis]) > 0.5:
                                    raise ValueError((case, bounds))
                        elif min(bounds["height"], bounds["width"]) <= 0:
                            raise ValueError((case, bounds))
                        state["tested_case"] = case
                        path.with_suffix(".json").write_text(json.dumps(state))
                        print(device, index, case["name"], flush=True)
                        break
            else:
                raise TimeoutError((device, index, state.get("fixture_name"), state.get("review_sequence")))
    finally:
        if previous is None:
            command.unlink(missing_ok=True)
        else:
            command.write_bytes(previous)
    if actions:
        run_actions(device, app, output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("devices", nargs="+")
    parser.add_argument("--variants", action="store_true")
    parser.add_argument("--actions", action="store_true")
    parser.add_argument("--case", action="append")
    args = parser.parse_args()
    names = {c["name"] for c in json.loads((ROOT / "../../src/native_contracts.json").read_text())}
    if set(args.case or []) - names:
        parser.error("Unknown native case")
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        jobs = [pool.submit(capture, d, args.app, args.output, args.case, args.actions, args.variants) for d in set(args.devices)]
        for job in jobs:
            job.result()
