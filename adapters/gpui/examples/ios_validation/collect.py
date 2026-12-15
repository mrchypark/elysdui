#!/usr/bin/env python3
"""Collect one complete catalogue validation run from a JSONL report file."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any


Record = dict[str, Any]
Failure = dict[str, Any]


def failure(reason: str, line: int | None = None, record: Any = None) -> Failure:
    item: Failure = {"reason": reason}
    if line is not None:
        item["line"] = line
    if record is not None:
        item["record"] = record
    return item


def load_runs(source: Path) -> tuple[list[tuple[Record, list[tuple[int, Any]]]], list[Failure]]:
    runs: list[tuple[Record, list[tuple[int, Any]]]] = []
    preamble_failures: list[Failure] = []
    current: list[tuple[int, Any]] | None = None

    try:
        lines = source.read_text(encoding="utf-8").splitlines()
    except OSError as error:
        return runs, [failure(f"cannot read source: {error}")]

    for line_number, text in enumerate(lines, start=1):
        if not text.strip():
            continue
        try:
            value = json.loads(text)
        except json.JSONDecodeError as error:
            entry: Any = failure(f"invalid JSON: {error.msg}", line_number)
            if current is None:
                preamble_failures.append(entry)
            else:
                current.append((line_number, entry))
            continue
        if not isinstance(value, dict):
            entry = failure("record is not a JSON object", line_number, value)
            if current is None:
                preamble_failures.append(entry)
            else:
                current.append((line_number, entry))
            continue
        if value.get("kind") == "run-start":
            current = []
            runs.append((value, current))
        elif current is not None:
            current.append((line_number, value))

    return runs, preamble_failures


def collect(source: Path) -> Record:
    runs, preamble_failures = load_runs(source)
    selected = next(
        ((marker, records) for marker, records in reversed(runs) if marker.get("mode") == "catalogue"),
        None,
    )
    if selected is None:
        failures = [failure("missing catalogue run-start marker")]
        if preamble_failures:
            failures.extend(preamble_failures)
        return {
            "source": str(source),
            "platform": None,
            "mode": None,
            "summary": {"fixtures_total": None, "fixtures_rendered": 0, "semantics": 0},
            "failing_records": failures,
            "failure_count": len(failures),
        }

    marker, entries = selected
    failures: list[Failure] = []
    if not isinstance(marker.get("platform"), str) or not marker["platform"]:
        failures.append(failure("catalogue run-start marker has no platform", record=marker))
    values: list[tuple[int, Record]] = []
    for line, entry in entries:
        if isinstance(entry, dict) and "reason" in entry and "line" in entry:
            failures.append(entry)
        else:
            values.append((line, entry))

    summaries = [(line, value) for line, value in values if value.get("kind") == "catalogue-summary"]
    total: int | None = None
    rendered = 0
    if not summaries:
        failures.append(failure("missing catalogue-summary"))
    else:
        summary_line, summary = summaries[-1]
        candidate = summary.get("total")
        if not isinstance(candidate, int) or isinstance(candidate, bool) or candidate < 0:
            failures.append(failure("catalogue-summary has invalid total", summary_line, summary))
        else:
            total = candidate
        if summary.get("failed") != 0:
            failures.append(failure("catalogue-summary reports failures", summary_line, summary))
        if total is not None and summary.get("passed") != total:
            failures.append(failure("catalogue-summary passed count does not equal total", summary_line, summary))

    fixtures = [(line, value) for line, value in values if value.get("kind") == "fixture"]
    for line, value in values:
        if value.get("status") == "failed":
            failures.append(failure("record reports failed status", line, value))

    if total is not None:
        by_index: dict[int, list[tuple[int, Record]]] = {}
        for line, fixture in fixtures:
            index = fixture.get("index")
            if not isinstance(index, int) or isinstance(index, bool):
                failures.append(failure("fixture has invalid index", line, fixture))
                continue
            if not 0 <= index < total:
                failures.append(failure("fixture index is outside catalogue total", line, fixture))
                continue
            by_index.setdefault(index, []).append((line, fixture))
        for index in range(total):
            records = by_index.get(index, [])
            if len(records) != 1:
                failures.append(
                    failure(
                        f"fixture index {index} has {len(records)} records; expected one rendered record"
                    )
                )
                continue
            line, fixture = records[0]
            if fixture.get("status") != "rendered":
                failures.append(failure(f"fixture index {index} is not rendered", line, fixture))
            else:
                rendered += 1

    semantic = [
        (line, value)
        for line, value in values
        if "id" in value and "status" in value and "kind" not in value
    ]
    if not semantic:
        failures.append(failure("missing semantic records"))
    for line, value in semantic:
        if value.get("status") != "passed":
            failures.append(failure("semantic record is not passed", line, value))

    return {
        "source": str(source),
        "platform": marker.get("platform"),
        "mode": marker.get("mode"),
        "summary": {
            "fixtures_total": total,
            "fixtures_rendered": rendered,
            "semantics": len(semantic),
        },
        "failing_records": failures,
        "failure_count": len(failures),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="validation.jsonl input path")
    parser.add_argument("output", type=Path, help="summary JSON output path")
    args = parser.parse_args()

    report = collect(args.source)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return 1 if report["failure_count"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
