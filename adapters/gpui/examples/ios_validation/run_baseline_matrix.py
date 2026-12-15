#!/usr/bin/env python3
"""Collect every fixture in bounded video batches; visual review is still required."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent


def header_counters(lines):
    # Vision reads the rendered slash as a vertical bar in some small counters.
    return re.findall(r"\b(\d+)\s*[/|]\s*2181\b", " ".join(lines))


def rows_match_build(rows, expected_build_id):
    if not expected_build_id:
        return True
    for row in rows:
        states = [row.get("state"), *row.get("page_states", [])]
        if not states or any(not isinstance(state, dict) or state.get("build_id") != expected_build_id for state in states):
            return False
    return True


def completed_batch(output, start, end, expected_build_id=None):
    candidates = [output, *output.parent.glob(output.name + "-attempt-*")]
    for candidate in candidates:
        marker = candidate / "batch-complete.json"
        if not marker.exists():
            continue
        saved = json.loads(marker.read_text())
        rows = saved.get("rows", [])
        if (saved.get("fixtures_captured") == end - start
                and {row["fixture_index"] for row in rows} == set(range(start, end))
                and (not expected_build_id or saved.get("expected_build_id") == expected_build_id and rows_match_build(rows, expected_build_id))):
            return candidate
    return None


def verify_capture_batch(output, start, end, header_ocr, expected_build_id=None):
    rows = {}
    for line in (output / "captures.jsonl").read_text().splitlines():
        row = json.loads(line)
        rows[row["fixture_index"]] = row
    if set(rows) != set(range(start, end)) or any(row["status"] != "captured_pending_identity_and_visual_review" for row in rows.values()):
        raise RuntimeError(f"incomplete capture batch {start}:{end}")
    if not rows_match_build(rows.values(), expected_build_id):
        raise RuntimeError(f"capture batch {start}:{end} belongs to a different native build")
    images = [str((output / name).resolve()) for row in rows.values() for name in row["screens"]]
    (output / "frame-list.json").write_text(json.dumps(images))
    raw = subprocess.check_output([str(header_ocr), str(output / "frame-list.json")], text=True)
    (output / "header-ocr.jsonl").write_text(raw)
    recognized = {Path(item["path"]).name: item for item in map(json.loads, raw.splitlines())}
    verified = 0
    for index, row in rows.items():
        row["identity"] = []
        for name in row["screens"]:
            header = recognized.get(name, {})
            matches = header_counters(header.get("header_text", []))
            expected = str(index + 1)
            if matches and expected not in matches:
                if not row.get("page_marker_verified", False):
                    raise RuntimeError(f"wrong fixture in extracted frame {name}: {matches}")
                row.setdefault("counter_review_required", []).append({"name": name, "ocr": matches, "expected": expected})
            row["identity"].append("verified" if expected in matches else "unverified")
            verified += row.get("page_marker_verified", False) or expected in matches
    summary = {"fixtures_captured": len(rows), "pages_captured": len(images),
               "page_identities_verified": verified, "visually_reviewed": 0,
               "status": "pending_visual_review", "rows": list(rows.values())}
    if expected_build_id:
        summary["expected_build_id"] = expected_build_id
    (output / "batch-complete.json").write_text(json.dumps(summary, indent=2))
    print(json.dumps({"start": start, "end": end, "captured": len(rows), "pages": len(images), "identity_verified": verified, "visual_reviewed": 0}), flush=True)


def capture_command(args, output, start, end):
    command = [sys.executable, str(HERE / "capture_matrix.py"), "--device", args.device,
               "--output", str(output), "--indices", f"{start}:{end}",
               "--expected-reduced-motion", "off", "--record-video", "--frame-extractor", str(args.frame_extractor)]
    if args.expected_build_id:
        command += ["--expected-build-id", args.expected_build_id]
    return command



def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--device", required=True)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--header-ocr", required=True, type=Path)
    parser.add_argument("--frame-extractor", required=True, type=Path)
    parser.add_argument("--batch-size", type=int, default=128)
    parser.add_argument("--count", type=int, default=2181)
    parser.add_argument("--expected-build-id", help="Reject capture and resume records from another native build")
    args = parser.parse_args()
    if args.batch_size <= 0 or args.count <= 0:
        parser.error("batch-size and count must be positive")
    args.output.mkdir(parents=True, exist_ok=True)
    configuration = {"device": args.device, "fixture_count": args.count,
                     "size": "large", "appearance": "light", "orientation": "portrait", "reduce_motion": False}
    if args.expected_build_id:
        configuration["expected_build_id"] = args.expected_build_id
    config = args.output / "run-configuration.json"
    if config.exists() and json.loads(config.read_text()) != configuration:
        raise ValueError("output directory belongs to another baseline configuration")
    config.write_text(json.dumps(configuration, indent=2))
    for start in range(0, args.count, args.batch_size):
        if (args.output / "PAUSE_REQUESTED").exists():
            print("Paused capture at a completed batch boundary; visual review remains pending.", flush=True)
            return
        end = min(start + args.batch_size, args.count)
        output = args.output / f"batch-{start:04d}-{end:04d}"
        if completed_batch(output, start, end, args.expected_build_id):
            continue
        if (output / "captures.jsonl").exists():
            latest = {}
            for line in (output / "captures.jsonl").read_text().splitlines():
                row = json.loads(line)
                latest[row["fixture_index"]] = row
            if set(latest) == set(range(start, end)) and all(row["status"] == "captured_pending_identity_and_visual_review" for row in latest.values()):
                verify_capture_batch(output, start, end, args.header_ocr, args.expected_build_id)
                continue
        # A partial movie remains evidence. A rerun uses a fresh attempt directory.
        attempt = output
        number = 1
        while (attempt / "capture.mov").exists():
            attempt = output.with_name(output.name + f"-attempt-{number}")
            number += 1
        output = attempt
        output.mkdir(parents=True, exist_ok=True)
        command = capture_command(args, output, start, end)
        with (output / "capture.log").open("w") as log:
            subprocess.run(command, stdout=log, stderr=subprocess.STDOUT, check=True)
        verify_capture_batch(output, start, end, args.header_ocr, args.expected_build_id)

if __name__ == "__main__":
    main()
