"""Compare visible native regions and enforce expected visual effects. Requires Pillow."""
import argparse
import json
from pathlib import Path

from PIL import Image, ImageChops
from rapid_native import has_marker


# Settings that intentionally have no effect on the initial, unpaused frame.
NO_INITIAL_VISUAL_CHANGE = {
    ("interaction/TouchMenu", "longPress"),
    ("finance/PointFigureChart", "reversal"),
    ("charts/AdvancedChart", "showHover"),
    ("charts/AdvancedChart", "revision"),
    ("charts/AdvancedChart", "resetToken"),
    ("charts/ParallelSetsChart", "dimensions"),
    ("charts/ContourChart", "points"),
    ("charts/HexbinChart", "points"),
    ("kit/LiveRegion", "assertive"),
    ("kit/WindowBorder", "shadowSize"),
    ("kit/WindowBorder", "resizeHitSize"),
    ("canvas/ToolLayer", "tool"),
    ("primitives/Raised", "priority"),
    ("dashboard/HealthCheck", "now"),
}


def region_diff(first, first_region, second, second_region):
    if first.size != second.size:
        return True
    top = min(first_region[1], second_region[1])
    bottom = max(first_region[3], second_region[3])
    x0 = min(first_region[0], second_region[0])
    x1 = max(first_region[2], second_region[2])
    box = (x0, max(0, top), min(first.width, x1), min(first.height, bottom))
    if box[2] <= box[0] or box[3] <= box[1]:
        raise ValueError("empty comparison region")
    return ImageChops.difference(first.crop(box), second.crop(box)).getbbox() is not None


def compare(folder):
    name_baselines = {}
    group_baselines = {}
    results = []
    sequences = set()
    for index, path in enumerate(sorted(folder.glob("[0-9]*.json"), key=lambda p: int(p.stem))):
        state = json.loads(path.read_text())
        case = state["tested_case"]
        name = case["name"]
        sequence = state["review_sequence"]
        with Image.open(path.with_suffix(".png")) as source:
            if (int(path.stem) != index or state["fixture_index"] != index
                    or name != state["fixture_name"] or sequence in sequences
                    or state.get("error") or state.get("review_error")
                    or not has_marker(source, state, sequence)):
                raise ValueError(f"Inconsistent capture at {path}")
            sequences.add(sequence)
            b = state["bounds"]["fixture"]
            sy = source.height / state["viewport"]["height"]
            sx = source.width / state["viewport"]["width"]
            # Compare only the fixture and its immediate neighbors, never the
            # status bar, home indicator or other system overlays.
            region = (0, max(0, int((b["y"] - 4) * sy)),
                      source.width, min(source.height, int((b["y"] + b["height"] + 4) * sy)))
            image = source.convert("RGB")
        props = case["props"]
        row = {"index": index, "name": name}
        comparison = case.get("comparison")
        if comparison:
            group = comparison["group"]
            row.update(group=group, role=comparison["role"])
            if comparison["role"] == "baseline":
                group_baselines[group] = (props, image, region)
            else:
                reference = group_baselines.get(group) or name_baselines[name]
                changed = region_diff(image, region, reference[1], reference[2])
                expected = comparison.get("expect_change", True)
                row.update(changed=changed, expected_change=expected)
                if changed != expected:
                    raise ValueError(f"Unexpected visual result for {group} at {path}: {changed} != {expected}")
        elif name not in name_baselines:
            name_baselines[name] = (props, image, region)
        else:
            original, reference, reference_region = name_baselines[name]
            changed_keys = [k for k in props if props[k] != original.get(k)]
            if len(changed_keys) != 1:
                raise ValueError(f"Expected one changed key at {path}: {changed_keys}")
            changed = region_diff(image, region, reference, reference_region)
            expected = (name, changed_keys[0]) not in NO_INITIAL_VISUAL_CHANGE
            row.update(property=changed_keys[0], changed=changed, expected_change=expected)
            if changed != expected:
                raise ValueError(f"Unexpected visual result for {name}.{changed_keys[0]} at {path}: {changed} != {expected}")
        results.append(row)
    return results


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    args = parser.parse_args()
    rows = compare(args.folder)
    if not rows:
        parser.error("No frames")
    print(json.dumps(rows, indent=2))
