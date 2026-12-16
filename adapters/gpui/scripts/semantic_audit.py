#!/usr/bin/env python3
"""Classify API rows with contract, renderer, and test-scope evidence.

Only explicit method-to-test mappings supply behavior evidence.
"""
import argparse
import gzip
import json
import re
from collections import Counter, defaultdict
from pathlib import Path


GPUI = Path(__file__).resolve().parents[1]
ROOT = GPUI.parents[1]
REVIEW = GPUI / "scripts/api-review.json"
TEST_FUNCTION = re.compile(r"\bfn\s+(\w+)\s*(?:<[^>]*>)?\s*\(")


def load_contracts(root=ROOT):
    with gzip.open(root / "adapters/gohtmx/catalogue_manifest.json.gz", "rt") as source:
        contracts = json.load(source)["contracts"]
    for name in ("core_contracts.json", "native_contracts.json"):
        contracts.extend(json.loads((root / "adapters/gpui/src" / name).read_text()))
    return {contract["name"]: contract for contract in contracts}


def load_files(directory, root=ROOT):
    return {path.relative_to(root).as_posix(): path.read_text() for path in directory.rglob("*.rs")}


def load_review(path=REVIEW):
    return json.loads(Path(path).read_text())


def test_functions(files):
    functions = {}
    for path, source in files.items():
        for match in TEST_FUNCTION.finditer(source):
            functions.setdefault(match.group(1), []).append(path)
    return functions


def passed_tests(log):
    if "test result: ok." not in log or re.search(r"^test result: FAILED", log, re.M):
        raise ValueError("Expected successful Rust test output")
    return set(re.findall(r"^test (?:\w+::)*(\w+) \.\.\. ok$", log, re.M))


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
    ("ely_gpui_component::forms::color::swatch::ColorSwatch", "forms/ColorSwatch", "on_click"): ("change", "color_swatch_renders_all_declared_options_and_the_last_changes_value_on_phone"),
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_delete"): ("ely:action",
        "native_tool_layer_delete_and_text_callbacks"),
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_text"): ("ely:action",
        "native_tool_layer_delete_and_text_callbacks"),
    ("ely_gpui_component::account::billing::SubscriptionCard", "account/SubscriptionCard", "on_change"): ("ely:action",
        "catalogue_declared_events_emit_from_interaction"),
    ("ely_gpui_component::account::billing::SubscriptionCard", "account/PlanBadge", "on_change"): ("ely:action",
        "catalogue_declared_events_emit_from_interaction"),
    ("ely_gpui_component::finance::controls::ChartTypeSwitcher", "finance/ChartTypeSwitcher", "on_change"): ("ely:action",
        "catalogue_declared_events_emit_from_interaction"),
    ("ely_gpui_component::finance::controls::IntervalSelector", "finance/IntervalSelector", "on_change"): ("ely:action",
        "catalogue_declared_events_emit_from_interaction"),
    ("ely_gpui_component::finance::controls::TimeRangeSelector", "finance/TimeRangeSelector", "on_change"): ("ely:action",
        "catalogue_declared_events_emit_from_interaction"),
    ("ely_gpui_component::forms::color::swatch::ColorSwatch", "forms/ColorPalette", "on_click"): ("change",
        "catalogue_declared_events_emit_from_interaction"),
    ("ely_gpui_component::forms::color::swatch::ColorSwatch", "forms/EyeDropper", "on_click"): ("ely:action",
        "catalogue_declared_events_emit_from_interaction"),
    ("ely_gpui_component::lists::item::ListItem", "lists/ListItem", "on_click"): ("change",
        "catalogue_declared_events_emit_from_interaction"),
    ("ely_gpui_component::menus::hosts::SplitButton", "menus/SplitButton", "on_click"): ("ely:action",
        "catalogue_declared_events_emit_from_interaction"),
    ("ely_gpui_component::navigation::nav::NavItem", "navigation/NavItem", "on_click"): ("change",
        "catalogue_declared_events_emit_from_interaction"),
    ("ely_gpui_component::shell::bars::StatusBarItem", "shell/StatusBarItem", "on_click"): ("ely:action",
        "catalogue_declared_events_emit_from_interaction"),
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_select"): ("change",
        "native_tool_layer_pointer_tools_emit_select_draw_move_resize_and_link"),
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_draw"): ("ely:action",
        "native_tool_layer_pointer_tools_emit_select_draw_move_resize_and_link"),
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_move"): ("ely:action",
        "native_tool_layer_pointer_tools_emit_select_draw_move_resize_and_link"),
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_resize"): ("ely:action",
        "native_tool_layer_pointer_tools_emit_select_draw_move_resize_and_link"),
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_link"): ("ely:action",
        "native_tool_layer_pointer_tools_emit_select_draw_move_resize_and_link"),
    ("ely_gpui_component::charts::advanced::element::AdvancedChart", "charts/AdvancedChart", "on_select"): ("change",
        "native_advanced_chart_tap_emits_change"),
}


# Upstream callbacks on a primary type that do not exist on its display-only
# or differently-interactive catalogue variants. Both the shared web renderer
# and the GPUI renderer agree on these variant surfaces.
VARIANT_NOT_APPLICABLE = {
    ("ely_gpui_component::account::billing::SubscriptionCard", "account/PaymentMethodForm", "on_change"):
        "PaymentMethodForm renders the payment form and submits ely:action; SubscriptionCard on_change is not part of this variant.",
    ("ely_gpui_component::account::billing::SubscriptionCard", "account/UsageQuota", "on_change"):
        "UsageQuota renders static quota meters in both the web and GPUI renderers; it has no interactive callback surface.",
    ("ely_gpui_component::forms::avatar::AvatarUpload", "data/AvatarUpload", "on_change"):
        "data/AvatarUpload is an Avatar display alias in both renderers; the shared SDUI surface exposes no upload interaction.",
}


# Assertions in SDUIValidationUITests.m with exact event payload checks.
NATIVE_PROPERTY_TESTS = (
    "native_contract_accepted_boundaries_render_without_errors",
    "native_contract_schema_boundaries_reject_invalid_values",
)

IOS_CHECKS = {
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_draw"):
        ("ely:action", "testNativeCanvasTools"),
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_select"):
        ("change", "testNativeCanvasTools"),
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_move"):
        ("ely:action", "testNativeCanvasTools"),
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_resize"):
        ("ely:action", "testNativeCanvasTools"),
    ("ely_gpui_component::canvas::tools::model::ToolLayer", "canvas/ToolLayer", "on_link"):
        ("ely:action", "testNativeCanvasTools"),
    ("ely_gpui_component::charts::advanced::element::AdvancedChart", "charts/AdvancedChart", "on_select"):
        ("change", "testNativeMenuAndChart"),
    ("ely_gpui_component::media::transcript::TranscriptView", "media/TranscriptView", "on_swap_speakers"):
        ("ely:action", "testNativeBatchEventValues"),
    ("ely_gpui_component::interaction::touch_menu::TouchMenu", "interaction/TouchMenu", "long_press"):
        ("longPress", "testNativeTouchMenu"),
}


def ios_passes(log):
    if "** TEST EXECUTE SUCCEEDED **" not in log or "** TEST EXECUTE FAILED **" in log:
        raise ValueError("Expected a complete successful XCTest run")
    return set(re.findall(r"^Test Case '-\[SDUIValidationUITests (testNative\w+)\]' passed", log, re.M))


CORE_ALIASES = {
    "button": "basic/button",
    "checkbox": "forms/Checkbox",
    "input": "forms/Input",
    "select": "forms/Select",
    "stack": "layout/Stack",
    "switch": "forms/Switch",
    "notice": "feedback/Alert",
    "text": "typography/Paragraph",
}


def contract_aliases(name, contract):
    names = {name}
    chapter = contract.get("chapter")
    primary = contract.get("primary")
    if isinstance(chapter, str) and isinstance(primary, str):
        names.add(f"{chapter}/{primary}")
    if name in CORE_ALIASES:
        names.add(CORE_ALIASES[name])
    return names


def renderer_files_for(component, contract, renderer_files):
    names = contract_aliases(component, contract)
    return sorted(
        path for path, source in renderer_files.items()
        if any(f'"{name}"' in source for name in names)
    )


def token_present(source, token):
    boundary = r"(?:^|[^A-Za-z0-9_])"
    return re.search(boundary + re.escape(token) + boundary, source) is not None


def load_property_evidence(cases_path, report_path):
    """Map bounded property cases to contract fields and verify their results."""
    cases = {}
    for line in Path(cases_path).read_text().splitlines():
        if not line.strip():
            continue
        case = json.loads(line)
        changed = case.get("changedKeys") or []
        if case.get("kind") == "property" and len(changed) == 1:
            cases[case["stableId"]] = (case["contract"], changed[0])
    evidence = defaultdict(lambda: {"cases": 0, "accepted": 0, "rejected": 0, "unexpected": 0})
    for line in Path(report_path).read_text().splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        pair = cases.get(row.get("case"))
        if pair is None:
            continue
        result = evidence[pair]
        result["cases"] += 1
        protocol = row.get("protocol")
        if protocol == "accepted_and_rendered":
            result["accepted"] += 1
        elif protocol == "rejected_as_expected":
            result["rejected"] += 1
        else:
            result["unexpected"] += 1
    for result in evidence.values():
        result["passed"] = result["cases"] > 0 and result["unexpected"] == 0
    return dict(evidence)


def load_event_evidence(path):
    """Collect events emitted by a fixture's own node during interaction."""
    observed = defaultdict(lambda: {"event_names": set(), "samples": []})
    for line in Path(path).read_text().splitlines():
        if not line.strip():
            continue
        record = json.loads(line)
        contract = record.get("contract")
        for event in record.get("events", []):
            if event.get("component_type") != contract:
                continue
            entry = observed[contract]
            entry["event_names"].add(event.get("event"))
            if len(entry["samples"]) < 4:
                entry["samples"].append({
                    "event": event.get("event"),
                    "value": event.get("value"),
                })
    return dict(observed)


def renderer_uses_upstream_component(paths, renderer_files):
    for path in paths:
        source = renderer_files[path]
        if "gpui_kit::component" in source or "use gpui_component" in source:
            return True
        if re.search(r"(?<!ely_)gpui_component::", source) is not None:
            return True
    return False


def classify(row, contracts, renderer_files, review, tests, test_files, passed, property_evidence=None, native_contracts=(), event_evidence=None):
    component = row.get("contract", row.get("component"))
    method = row.get("method")
    kind = "event" if row.get("kind") == "callback" or "event" in row else "property"
    candidates = row.get("candidates") or []
    key = (row.get("path"), component, method)
    mapped = CHECKS.get(key) or IOS_CHECKS.get(key)
    field = mapped[0] if mapped else row.get(kind, candidates[0] if len(candidates) == 1 else None)
    result = dict(path=row.get("path"), method=method, component=component, field=field,
                  kind=kind, status="unproven", evidence={}, missing=[])
    if method == "new":
        result["status"] = "constructor"
        return result
    if row.get("status") in {"host", "part"}:
        result["status"] = "host_or_part"
        return result
    if row.get("status") == "embedded":
        result["status"] = "embedded"
        return result
    if row.get("status") == "alternative":
        result["status"] = "alternative"
        return result
    contract = contracts.get(component)
    if not contract:
        result["missing"] = ["contract"]
        return result
    if not field:
        # The normalized API method has no declared property or event in this
        # contract. Record that fact instead of leaving an unclassified row.
        fields = contract.get("events", []) if kind == "event" else contract.get("properties", {})
        result["status"] = "outside_contract_surface"
        result["evidence"].update(
            contract=component,
            declared_field_count=len(fields),
            method_normalized=re.sub(r"[^a-z0-9]", "", method.removeprefix("on_").lower()),
            normalized_match=False,
        )
        if kind == "event" and contract.get("events"):
            result["evidence"]["generic_events"] = list(contract["events"])
            declared_events = contract["events"]
            if "ely:action" in declared_events:
                result["evidence"]["unbound_kind"] = "callback_generic_action"
            elif method.startswith("on_") and "change" in declared_events:
                result["evidence"]["unbound_kind"] = "callback_generic_change"
            elif method.startswith("on_") and "click" in declared_events:
                result["evidence"]["unbound_kind"] = "callback_generic_click"
            else:
                result["evidence"]["unbound_kind"] = "callback_without_declared_event"
        else:
            normalized = result["evidence"]["method_normalized"]
            near = [
                field for field in contract.get("properties", {})
                if normalized and (
                    normalized in re.sub(r"[^a-z0-9]", "", field.lower())
                    or re.sub(r"[^a-z0-9]", "", field.lower()) in normalized
                )
            ]
            result["evidence"]["unbound_kind"] = (
                "property_near_alias" if near else "property_unexposed"
            )
            if near:
                result["evidence"]["near_properties"] = sorted(near)[:8]
        result["missing"] = []
        return result
    declared = contract.get("events" if kind == "event" else "properties", {})
    if field not in declared:
        result["missing"] = ["contract"]
        return result
    result["evidence"]["contract"] = component
    if key in VARIANT_NOT_APPLICABLE:
        result["evidence"]["variant"] = VARIANT_NOT_APPLICABLE[key]
        result["status"] = "not_applicable_variant"
        result["missing"] = []
        return result
    review_row = review.get(row.get("path"), {})
    source_paths = [path for path in review_row.get("files", []) if path in renderer_files]
    reviewed = (review_row.get("status") == "direct"
                and component in review_row.get("contracts", []) and source_paths)
    if reviewed:
        result["evidence"]["renderer"] = source_paths
        result["evidence"]["renderer_detection"] = "manual_direct_review"
    else:
        detected = renderer_files_for(component, contract, renderer_files)
        if detected:
            result["evidence"]["renderer"] = detected
            result["evidence"]["renderer_detection"] = "canonical_contract_literal"
            result["evidence"]["renderer_token_match"] = any(
                token_present(renderer_files[path], method)
                or token_present(renderer_files[path], field)
                for path in detected
            )
    if "renderer" not in result["evidence"]:
        result["missing"].append("renderer")
    if (str(row.get("path", "")).startswith("gpui_component::")
            and result["evidence"].get("renderer")
            and not renderer_uses_upstream_component(result["evidence"]["renderer"], renderer_files)):
        result["evidence"]["renderer_detection"] = "ely_fork_renderer_for_upstream_candidate"
        result["status"] = "unused_upstream_candidate"
        result["missing"] = []
        return result
    scope_names = contract_aliases(component, contract)
    scoped = sorted({name for name, paths in tests.items() if name in passed
                     and any(any(f'"{alias}"' in test_files.get(path, "")
                                 for alias in scope_names)
                             for path in paths)})
    if scoped:
        result["evidence"]["passed_test_scope"] = scoped
    if "renderer" in result["evidence"]:
        result["status"] = "source_backed_static_match"
    matrix = (property_evidence or {}).get((component, field)) if kind == "property" else None
    if matrix is not None:
        result["evidence"].update(
            property_matrix_cases=matrix["cases"],
            property_matrix_accepted=matrix["accepted"],
            property_matrix_rejected=matrix["rejected"],
            property_matrix_unexpected=matrix["unexpected"],
        )
        if matrix["passed"] and "renderer" in result["evidence"]:
            result.update(status="property_matrix_passed", missing=[])
    if (kind == "property" and component in native_contracts
            and "renderer" in result["evidence"]
            and all(test in passed for test in NATIVE_PROPERTY_TESTS)):
        result["evidence"]["native_boundary_tests"] = list(NATIVE_PROPERTY_TESTS)
        result.update(status="property_matrix_passed", missing=[])
    if kind == "event" and "renderer" in result["evidence"]:
        observed = None
        if event_evidence:
            for candidate_name in contract_aliases(component, contract):
                observed = event_evidence.get(candidate_name)
                if observed:
                    break
        event_names = observed["event_names"] if observed else set()
        alternate = {"change": "ely:change", "ely:change": "change"}.get(field)
        if observed and (field in event_names or alternate in event_names):
            result["evidence"]["runtime_event_observation"] = True
            if field not in event_names and alternate in event_names:
                result["evidence"]["equivalent_event"] = alternate
            result["evidence"]["observed_event_samples"] = observed["samples"]
            result.update(status="event_interaction_observed", missing=[])
    if key in IOS_CHECKS and "ios:" + mapped[1] in passed and "renderer" in result["evidence"]:
        result["evidence"]["ios_test"] = mapped[1]
        result.update(status="behavior_test_passed", missing=[])
    if key in CHECKS and mapped[1] in tests:
        result["evidence"]["behavior_test"] = mapped[1]
        if mapped[1] in passed and len(tests[mapped[1]]) == 1:
            result.update(status="behavior_test_passed", missing=[])
    return result


def audit_rows(rows, contracts, renderer_files, test_files, review=None, passed=(),
               property_evidence=None, native_contracts=(), event_evidence=None):
    review = load_review() if review is None else review
    tests = test_functions(test_files)
    passed = set(passed)
    return [dict(row=index, **classify(row if isinstance(row, dict) else {}, contracts,
                                       renderer_files, review, tests, test_files, passed,
                                       property_evidence, native_contracts, event_evidence))
            for index, row in enumerate(rows)]


def read_rows(path):
    text = Path(path).read_text().strip()
    if not text:
        return []
    if text.startswith("["):
        return json.loads(text)
    return [json.loads(line) for line in text.splitlines() if line.strip()]


def report(rows, root=ROOT, passed=(), review=None, property_evidence=None,
           event_evidence=None):
    gpui = root / "adapters/gpui"
    native_contracts = {
        contract["name"]
        for contract in json.loads((gpui / "src/native_contracts.json").read_text())
    }
    results = audit_rows(
        rows, load_contracts(root), load_files(gpui / "src", gpui),
        load_files(gpui / "tests", gpui), review, passed, property_evidence,
        native_contracts, event_evidence,
    )
    return {"summary": {"rows": len(results), **Counter(row["status"] for row in results)},
            "rows": results}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", help="JSON array or JSONL rows from check_review.py")
    parser.add_argument("--output", type=Path, help="write the JSON report to this file")
    parser.add_argument("--test-log", type=Path, help="successful Rust test output")
    parser.add_argument("--ios-log", type=Path, action="append", default=[],
                        help="Require the same XCTest to pass in each supplied simulator log")
    parser.add_argument("--property-cases", type=Path,
                        help="JSONL property cases whose stable IDs map to contract fields")
    parser.add_argument("--property-report", type=Path,
                        help="JSONL protocol/render report emitted for --property-cases")
    parser.add_argument("--event-report", type=Path,
                        help="JSONL runtime event observations emitted by the fixture audit")
    args = parser.parse_args()
    if bool(args.property_cases) != bool(args.property_report):
        parser.error("--property-cases and --property-report must be supplied together")
    property_evidence = (load_property_evidence(args.property_cases, args.property_report)
                         if args.property_cases else None)
    event_evidence = load_event_evidence(args.event_report) if args.event_report else None
    passed = passed_tests(args.test_log.read_text()) if args.test_log else set()
    if args.ios_log:
        shared = set.intersection(*(ios_passes(path.read_text()) for path in args.ios_log))
        passed.update("ios:" + name for name in shared)
    output = json.dumps(report(read_rows(args.input), passed=passed,
                               property_evidence=property_evidence,
                               event_evidence=event_evidence), indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.write_text(output)
    else:
        print(output, end="")


if __name__ == "__main__":
    main()
