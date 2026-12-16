#!/usr/bin/env python3
"""Run the complete GPUI API semantic audit from method extraction to verdict.

The run fails when any API row remains static or unproven. Native iOS action
logs can be supplied with --ios-log for the rows whose behavior is verified on
the simulator.
"""
import argparse
import gzip
import json
import os
import subprocess
import sys
from pathlib import Path


GPUI = Path(__file__).resolve().parents[1]
ROOT = GPUI.parents[1]

FOCUSED_TESTS = (
    "advanced_render",
    "calendar_callbacks",
    "catalogue_remaining_disabled_behavior",
    "tool_registry_behavior",
    "color_swatch_behavior",
    "native_contract_edges",
)


def fail(message):
    raise SystemExit(message)


def run(command, *, cwd=GPUI, env=None, log=None):
    print("+", " ".join(str(part) for part in command), flush=True)
    merged = dict(os.environ)
    merged.update(env or {})
    if log is None:
        subprocess.run(command, cwd=cwd, env=merged, check=True)
        return
    with log.open("w") as stream:
        subprocess.run(
            command,
            cwd=cwd,
            env=merged,
            stdout=stream,
            stderr=subprocess.STDOUT,
            check=True,
        )


def cargo(audit, *args, env=None, log=None):
    run(
        ["rustup", "run", audit.toolchain, "cargo", *args],
        env=env,
        log=log,
    )


def load_contracts():
    with gzip.open(ROOT / "adapters/gohtmx/catalogue_manifest.json.gz", "rt") as source:
        contracts = json.load(source)["contracts"]
    for name in ("core_contracts.json", "native_contracts.json"):
        contracts.extend(json.loads((GPUI / "src" / name).read_text()))
    return {contract["name"]: contract for contract in contracts}


def load_fixture_props():
    fixtures = {}
    with gzip.open(ROOT / "adapters/gohtmx/testdata/catalogue_fixtures.json.gz", "rt") as source:
        for fixture in json.load(source):
            fixtures.setdefault(fixture["name"], fixture.get("props", {}))
    native = json.loads((GPUI / "examples/ios_validation/native_cases.json").read_text())
    for case in native:
        root = case.get("root", case)
        kind = root.get("type", case.get("name"))
        fixtures.setdefault(kind, root.get("props", {}))
    return fixtures


def sample_for_schema(schema):
    if "default" in schema:
        return schema["default"]
    if isinstance(schema.get("enum"), list) and schema["enum"]:
        return schema["enum"][0]
    values = schema.get("oneOf")
    if isinstance(values, list) and values:
        return sample_for_schema(values[0])
    kind = schema.get("type")
    if kind == "string":
        return "x"
    if kind == "integer":
        return schema.get("min", 1)
    if kind == "number":
        return schema.get("min", 1)
    if kind == "boolean":
        return False
    if kind == "array":
        return []
    if kind == "object":
        return {}
    return None


def required_props(contract, known):
    props = dict(known)
    for name, schema in contract.get("properties", {}).items():
        if name not in props and schema.get("required") is True:
            props[name] = sample_for_schema(schema)
    return props


def write_event_targets(path, components, contracts, fixtures):
    targets = []
    for component in components:
        contract = contracts.get(component)
        if contract is None:
            continue
        base = fixtures.get(component, {})
        targets.append({
            "name": component,
            "props": required_props(contract, base),
        })
    path.write_text(json.dumps(targets, ensure_ascii=False, indent=2) + "\n")
    return targets


def write_combined(destination, sources):
    with destination.open("w") as output:
        for source in sources:
            if source.exists():
                output.write(source.read_text())


def inspect_report(path):
    report = json.loads(path.read_text())
    summary = report["summary"]
    unresolved = [
        row for row in report["rows"]
        if row["status"] in {"source_backed_static_match", "unproven"}
    ]
    return summary, unresolved


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--output-dir",
        type=Path,
        default=GPUI / "target" / "semantic-audit",
        help="directory for every generated case, report, and test log",
    )
    parser.add_argument("--toolchain", default="1.100.1")
    parser.add_argument(
        "--ios-log",
        type=Path,
        action="append",
        default=[],
        help="passing XCTest actions.log for one simulator; repeat per device",
    )
    args = parser.parse_args()
    for ios_log in args.ios_log:
        if not ios_log.exists():
            fail(f"missing iOS action log: {ios_log}")
    output = args.output_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)

    methods = output / "methods.jsonl"
    print("+", "check_review.py", flush=True)
    with methods.open("w") as stream:
        subprocess.run(
            [sys.executable, "-B", "scripts/check_review.py"],
            cwd=GPUI,
            stdout=stream,
            check=True,
        )

    logs = []
    grid_events = output / "grid-events.jsonl"
    grid_log = output / "grid-contract-test.log"
    grid_case = "gpui_clicks_and_audits_all_catalogue_fixtures"
    cargo(
        args,
        "test",
        "--features",
        "diagnostics",
        "--test",
        "contract_tests",
        grid_case,
        "--",
        "--exact",
        "--nocapture",
        env={
            "GPUI_A11Y_ACTIVE": "1",
            "SDUI_EVENT_REPORT": str(grid_events),
        },
        log=grid_log,
    )
    logs.append(grid_log)

    behavior_events = output / "behavior-events.jsonl"
    behavior_log = output / "declared-event-behavior.log"
    cargo(
        args,
        "test",
        "--features",
        "diagnostics",
        "--test",
        "declared_event_behavior",
        "catalogue_declared_events_emit_from_interaction",
        "--",
        "--exact",
        "--nocapture",
        env={"SDUI_EVENT_AUDIT_REPORT": str(behavior_events)},
        log=behavior_log,
    )
    logs.append(behavior_log)

    for target in FOCUSED_TESTS:
        log = output / f"{target}.log"
        cargo(
            args,
            "test",
            "--features",
            "diagnostics",
            "--test",
            target,
            "--",
            "--nocapture",
            env={"GPUI_A11Y_ACTIVE": "1"},
            log=log,
        )
        logs.append(log)

    merged_behavior = output / "grid-and-behavior-events.jsonl"
    write_combined(merged_behavior, [grid_events, behavior_events])
    all_logs = output / "all-test-logs.log"
    write_combined(all_logs, logs)
    preliminary = output / "semantic-preliminary.json"
    run(
        [
            sys.executable,
            "-B",
            "scripts/semantic_audit.py",
            str(methods),
            "--output",
            str(preliminary),
            "--test-log",
            str(all_logs),
            "--event-report",
            str(merged_behavior),
        ]
    )
    report = json.loads(preliminary.read_text())
    targets_needed = sorted({
        row["component"]
        for row in report["rows"]
        if row["status"] == "source_backed_static_match" and row["kind"] == "event"
    })
    targets_path = output / "event-targets.json"
    targets = write_event_targets(
        targets_path, targets_needed, load_contracts(), load_fixture_props()
    )
    print(f"accessibility event targets: {len(targets)}", flush=True)

    a11y_events = output / "a11y-events.jsonl"
    a11y_log = output / "declared-event-a11y.log"
    cargo(
        args,
        "test",
        "--features",
        "diagnostics",
        "--test",
        "declared_event_audit",
        "declared_events_fire_from_accessible_actions",
        "--",
        "--ignored",
        "--exact",
        "--nocapture",
        env={
            "GPUI_A11Y_ACTIVE": "1",
            "SDUI_EVENT_TARGETS": str(targets_path),
            "SDUI_EVENT_A11Y_REPORT": str(a11y_events),
        },
        log=a11y_log,
    )
    logs.append(a11y_log)

    combined_events = output / "events.jsonl"
    write_combined(combined_events, [grid_events, behavior_events, a11y_events])
    write_combined(all_logs, logs)

    # Pick property pairs from what remains static after event and behavior evidence.
    static_report = output / "semantic-static.json"
    run(
        [
            sys.executable,
            "-B",
            "scripts/semantic_audit.py",
            str(methods),
            "--output",
            str(static_report),
            "--test-log",
            str(all_logs),
            "--event-report",
            str(combined_events),
        ]
    )
    cases = output / "property-cases.jsonl"
    run(
        [
            sys.executable,
            "-B",
            "scripts/generate_property_cases.py",
            "--audit-report",
            str(static_report),
            "--output",
            str(cases),
        ]
    )
    property_report = output / "property-report.jsonl"
    property_log = output / "property-matrix.log"
    cargo(
        args,
        "test",
        "--features",
        "diagnostics",
        "--test",
        "property_matrix",
        "generated_property_cases_validate_protocol_and_render",
        "--",
        "--ignored",
        "--exact",
        "--nocapture",
        env={
            "SDUI_RISK_CASES": str(cases),
            "SDUI_RISK_REPORT": str(property_report),
        },
        log=property_log,
    )
    logs.append(property_log)
    write_combined(all_logs, logs)
    final_report = output / "semantic-report.json"
    command = [
        sys.executable,
        "-B",
        "scripts/semantic_audit.py",
        str(methods),
        "--output",
        str(final_report),
        "--test-log",
        str(all_logs),
        "--property-cases",
        str(cases),
        "--property-report",
        str(property_report),
        "--event-report",
        str(combined_events),
    ]
    for ios_log in args.ios_log:
        command.extend(["--ios-log", str(ios_log.resolve())])
    run(command)
    summary, unresolved = inspect_report(final_report)
    print(json.dumps(summary, indent=2, sort_keys=True), flush=True)
    if unresolved:
        for row in unresolved[:25]:
            print(
                f"unresolved: {row['kind']} {row['component']} {row['method']} "
                f"({row['status']})",
                file=sys.stderr,
            )
        fail(f"{len(unresolved)} unresolved API rows in {final_report}")
    print(f"all {summary['rows']} API rows classified; report: {final_report}")


if __name__ == "__main__":
    main()
