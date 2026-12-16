#!/usr/bin/env python3
"""Audit semantic rows against GPUI contracts, renderer source, and Rust tests.

Literal matches are search leads. Only explicit behavior checks can supply
runtime evidence for a specific mapping.
"""
import argparse
import gzip
import re
from collections import defaultdict
import json
from collections import Counter
from pathlib import Path


GPUI = Path(__file__).resolve().parents[1]
ROOT = GPUI.parents[1]


def load_contracts(root=ROOT):
    with gzip.open(root / "adapters/gohtmx/catalogue_manifest.json.gz", "rt") as source:
        contracts = json.load(source)["contracts"]
    for name in ("core_contracts.json", "native_contracts.json"):
        contracts.extend(json.loads((root / "adapters/gpui/src" / name).read_text()))
    return {contract["name"]: contract for contract in contracts}


def load_files(directory):
    return {
        path.relative_to(ROOT).as_posix(): path.read_text()
        for path in directory.rglob("*.rs")
    }


def literal_index(files):
    index = defaultdict(set)
    for path, source in files.items():
        for field in re.findall(r'"([^"\n]{1,160})"', source):
            index[field].add(path)
    return index


# Explicit payload checks. Never promote a name match to a passing behavior.
CLICK = "native_click_updates_selection_and_emits_exact_value"
LADDER = "ladder_and_dialog_emit_scope_and_payload"
CALENDAR = "calendar_day_emits_create_and_resize_actions_with_an_overlay"
CHECKS = {
    ("ely_gpui_component::navigation::bottom_bar::BottomNavBar", "navigation/BottomNavBar", "on_select"): ("change", CLICK),
    ("ely_gpui_component::media::transcript::TranscriptView", "media/TranscriptView", "on_seek"): ("change", CLICK),
    ("ely_gpui_component::finance::tape::DomLadder", "finance/DomLadder", "on_trade"): ("ely:action", LADDER),
    ("ely_gpui_component::overlays::delete_message::DeleteMessageDialog", "overlays/DeleteMessageDialog", "on_delete_for_me"): ("ely:action", LADDER),
    ("ely_gpui_component::overlays::delete_message::DeleteMessageDialog", "overlays/DeleteMessageDialog", "on_delete_for_everyone"): ("ely:action", LADDER),
    ("ely_gpui_component::overlays::delete_message::DeleteMessageDialog", "overlays/DeleteMessageDialog", "busy"): ("busy", LADDER),
    ("ely_gpui_component::messaging::mentions::MentionText", "messaging/MentionText", "on_mention"): ("ely:action",
        "mention_action_keeps_handle_and_does_not_change_value"),
    ("ely_gpui_component::calendar::days::CalendarDays", "calendar/CalendarDayView", "on_create"): ("ely:action", CALENDAR),
    ("ely_gpui_component::calendar::days::CalendarDays", "calendar/CalendarDayView", "on_resize"): ("ely:action", CALENDAR),
    ("ely_gpui_component::tooling::playground::Playground", "tooling/PlaygroundPanel", "disabled"): ("disabled",
        "whitespace_and_playground_disable_local_focus_and_value_mutation"),
    ("ely_gpui_component::agent::registry::ToolRegistry", "agent/ToolRegistry Panel", "on_access"): ("ely:change",
        "tool_registry_filters_once_per_edit_and_emits_access_change_and_action"),
    ("ely_gpui_component::agent::registry::ToolRegistry", "agent/ToolRegistry Panel", "disabled"): ("disabled", "disabled_tool_registry_is_inert"),
}


def audit_rows(rows, contracts, renderer_files, test_files, passed=()):
    renderer = literal_index(renderer_files)
    tests = literal_index(test_files)
    functions = {name for source in test_files.values()
                 for name in re.findall(r"\bfn (\w+)\(", source)}
    results = []
    for index, row in enumerate(rows):
        row = row if isinstance(row, dict) else {}
        component = row.get("contract", row.get("component"))
        method = row.get("method")
        kind = "event" if row.get("kind") == "callback" or "event" in row else "property"
        mapped = CHECKS.get((row.get("path"), component, method))
        candidates = row.get("candidates") or []
        field = mapped[0] if mapped else row.get(kind, candidates[0] if len(candidates) == 1 else None)
        result = dict(row=index, path=row.get("path"), method=method, component=component,
                      field=field, kind=kind, status="unproven", evidence={})
        results.append(result)
        contract = contracts.get(component)
        if method == "new":
            result.update(status="constructor", missing=[])
            continue
        if not component and row.get("status") in {"host", "part"}:
            result.update(status="host_or_part", missing=[])
            continue
        if not contract:
            result["missing"] = ["contract"]
            continue
        if not field:
            result["missing"] = ["mapping"]
            continue
        declared = contract.get("events" if kind == "event" else "properties", {})
        if field not in declared:
            result["missing"] = ["contract"]
            continue
        sources = renderer[component] & renderer[field]
        checks = tests[component] & tests[field]
        result["evidence"] = dict(renderer=sorted(sources), test=sorted(checks))
        result["missing"] = [k for k, v in (("renderer", sources), ("test", checks)) if not v]
        if sources and checks:
            result["status"] = "literal_candidate"
        if mapped and mapped[1] in functions:
            result["evidence"]["behavior_test"] = mapped[1]
            if mapped[1] in passed:
                result.update(status="behavior_test_passed", missing=[])
    return results


def read_rows(path):
    text = Path(path).read_text().strip()
    if not text:
        return []
    if text.startswith("["):
        return json.loads(text)
    return [json.loads(line) for line in text.splitlines() if line.strip()]


def report(rows, root=ROOT, passed=()):
    results = audit_rows(
        rows,
        load_contracts(root),
        load_files(root / "adapters/gpui/src"),
        load_files(root / "adapters/gpui/tests"), passed,
    )
    counts = Counter(result["status"] for result in results)
    return {"summary": {"rows": len(results), **counts}, "rows": results}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", help="JSON array or JSONL semantic rows")
    parser.add_argument("--output", type=Path, help="write the JSON report to this file")
    parser.add_argument("--test-log", type=Path, help="Fresh Rust test output for this build")
    args = parser.parse_args()
    passed = set()
    if args.test_log:
        log = args.test_log.read_text()
        if "test result: ok." not in log or "FAILED" in log:
            parser.error("Expected a successful Rust test log")
        passed.update(re.findall(r"^test (?:\w+::)*(\w+) \.\.\. ok$", log, re.M))
    output = json.dumps(report(read_rows(args.input), passed=passed), indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.write_text(output)
    else:
        print(output, end="")


if __name__ == "__main__":
    main()
