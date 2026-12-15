#!/usr/bin/env python3
"""Generate non-Cartesian nested boundary cases supplementary to v4."""

from __future__ import annotations

import argparse
import copy
import gzip
import io
import json
from collections import Counter
from collections.abc import Iterator
from pathlib import Path
from typing import Any

import risk_matrix_plan as v4


# Do not emit a 4,096-item profile for every array. Arrays without declared
# cardinality constraints receive only item-leaf coverage.
SHARED_ARRAY_PROFILE = "one representative item; cardinality values only when minItems or maxItems is declared"


def contract_schema(contract: dict[str, Any]) -> dict[str, Any]:
    return {"type": "object", "properties": contract.get("properties", {}), "additionalProperties": False}


def unique(values: list[Any]) -> list[Any]:
    return list(v4.unique_values(values))


def scalar_values(schema: dict[str, Any]) -> list[tuple[Any, str]]:
    values: list[tuple[Any, str]] = []
    kind = schema.get("type")
    if kind == "boolean":
        values.extend([(v4.ABSENT, "absent"), (False, "boolean-false"), (True, "boolean-true")])
    elif kind == "string":
        if isinstance(schema.get("minLength"), int):
            values.extend([("a" * max(0, schema["minLength"] - 1), "minLength-1"), ("a" * schema["minLength"], "minLength")])
        if isinstance(schema.get("maxLength"), int):
            values.extend([("a" * schema["maxLength"], "maxLength"), ("a" * (schema["maxLength"] + 1), "maxLength+1")])
    elif kind in ("integer", "number"):
        for key, delta, label in (("min", -1, "min-1"), ("min", 0, "min"), ("max", 0, "max"), ("max", 1, "max+1")):
            if isinstance(schema.get(key), (int, float)):
                values.append((schema[key] + delta, label))
    values.extend((value, "v4-boundary") for value in v4.boundary_values(schema, None))
    if isinstance(schema.get("enum"), list):
        values = [(v4.ABSENT, "absent"), *((value, "enum") for value in schema["enum"])]
    seen: set[str] = set()
    result: list[tuple[Any, str]] = []
    for value, label in values:
        marker = json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        if marker not in seen:
            seen.add(marker)
            result.append((value, label))
    return result


def array_values(schema: dict[str, Any], baseline: Any) -> list[tuple[Any, str]]:
    item = v4.valid_sample(schema.get("items", {}), baseline[0] if isinstance(baseline, list) and baseline else None)
    result: list[tuple[Any, str]] = []
    for key, delta, label in (("minItems", -1, "minItems-1"), ("minItems", 0, "minItems"), ("maxItems", 0, "maxItems"), ("maxItems", 1, "maxItems+1")):
        if isinstance(schema.get(key), int):
            result.append(([copy.deepcopy(item) for _ in range(max(0, schema[key] + delta))], label))
    seen: set[str] = set()
    unique_result: list[tuple[Any, str]] = []
    for value, label in result:
        marker = json.dumps(value, sort_keys=True, separators=(",", ":"))
        if marker not in seen:
            seen.add(marker)
            unique_result.append((value, label))
    return unique_result


def leaf_targets(schema: dict[str, Any], schema_path: list[str], json_path: list[str], baseline: Any,
                 branches: dict[tuple[str, ...], tuple[int, dict[str, Any]]] | None = None) -> Iterator[tuple[list[str], list[str], Any, str, dict[tuple[str, ...], tuple[int, dict[str, Any]]]]]:
    branches = branches or {}
    if schema.get("nullable") is True:
        yield schema_path, json_path, None, "nullable-null", branches
    if schema.get("oneOf"):
        for index, child in enumerate(schema["oneOf"]):
            selected = dict(branches)
            selected[tuple(schema_path)] = (index, child)
            child_baseline = baseline if v4.schema_accepts(child, baseline) else v4.valid_sample(child, None)
            yield from leaf_targets(child, schema_path + [f"oneOf[{index}]"], json_path, child_baseline, selected)
        return
    kind = schema.get("type")
    if kind == "object":
        source = baseline if isinstance(baseline, dict) else {}
        for name, child in schema.get("properties", {}).items():
            yield from leaf_targets(child, schema_path + [name], json_path + [name], source.get(name), branches)
        return
    if kind == "array":
        for value, label in array_values(schema, baseline):
            yield schema_path, json_path, value, label, branches
        sample = baseline[0] if isinstance(baseline, list) and baseline else None
        yield from leaf_targets(schema.get("items", {}), schema_path + ["items"], json_path + ["0"], sample, branches)
        return
    for value, label in scalar_values(schema):
        yield schema_path, json_path, value, label, branches


def child_schema(schema: dict[str, Any], segment: str) -> dict[str, Any]:
    if schema.get("type") == "object":
        return schema.get("properties", {}).get(segment, {})
    if schema.get("type") == "array":
        return schema.get("items", {})
    return {}


def set_path(value: Any, schema: dict[str, Any], schema_path: list[str], path: list[str], replacement: Any,
             branches: dict[tuple[str, ...], tuple[int, dict[str, Any]]]) -> Any:
    if schema.get("oneOf"):
        index, branch = branches.get(tuple(schema_path), next(((index, child) for index, child in enumerate(schema["oneOf"]) if v4.schema_accepts(child, value)), (0, schema["oneOf"][0])))
        return set_path(value, branch, schema_path + [f"oneOf[{index}]"], path, replacement, branches)
    if not path:
        return copy.deepcopy(replacement)
    segment, tail = path[0], path[1:]
    if schema.get("type") == "object":
        result = copy.deepcopy(value) if isinstance(value, dict) and v4.schema_accepts(schema, value) else v4.required_object(schema)
        if not tail and v4.is_absent(replacement):
            result.pop(segment, None)
            return result
        result[segment] = set_path(result.get(segment), child_schema(schema, segment), schema_path + [segment], tail, replacement, branches)
        return result
    if schema.get("type") == "array":
        result = copy.deepcopy(value) if isinstance(value, list) else []
        index = int(segment)
        while len(result) <= index:
            result.append(v4.valid_sample(schema.get("items", {}), None))
        if not tail and v4.is_absent(replacement):
            result.pop(index)
            return result
        result[index] = set_path(result[index], child_schema(schema, segment), schema_path + ["items"], tail, replacement, branches)
        return result
    return copy.deepcopy(replacement)


def changed_props(baseline: dict[str, Any], contract: dict[str, Any], path: list[str], value: Any,
                  branches: dict[tuple[str, ...], tuple[int, dict[str, Any]]]) -> dict[str, Any]:
    result = copy.deepcopy(baseline)
    top = path[0]
    top_schema = contract["properties"][top]
    if len(path) == 1 and v4.is_absent(value):
        result.pop(top, None)
    else:
        result[top] = set_path(result.get(top), top_schema, [top], path[1:], value, branches)
    return result


def make_case(contract: dict[str, Any], contract_index: int, fixture_index: int, props: dict[str, Any], schema_path: list[str], json_path: list[str], label: str) -> dict[str, Any]:
    whole = contract_schema(contract)
    accepts = v4.schema_accepts(whole, props)
    case = {
        "contract": contract["name"],
        "baselineFixtureIndex": fixture_index,
        "actualProps": props,
        "changedKeys": [json_path[0]],
        "expectedOracleCategory": "layoutreview" if accepts else "reject",
        "sourceContractPaths": [f"contracts[{contract_index}].properties." + ".".join(schema_path)],
        "kind": "nested-boundary",
        "environment": v4.DEFAULT_ENVIRONMENT,
        "nestedBoundary": {
            "jsonPath": "$.props." + ".".join(json_path),
            "selection": label,
            "knownRejectNegativeControl": not accepts
        }
    }
    case["stableId"] = v4.stable_id(case)
    return case


def iter_cases(manifest: dict[str, Any], fixtures: list[dict[str, Any]]) -> Iterator[dict[str, Any]]:
    indices = v4.fixture_index_by_name(fixtures)
    for contract_index, contract in enumerate(manifest["contracts"]):
        fixture_index = indices.get(contract["name"])
        if fixture_index is None:
            continue
        baseline = copy.deepcopy(fixtures[fixture_index].get("props", {}))
        for top, schema in sorted(contract.get("properties", {}).items()):
            for schema_path, json_path, value, label, branches in leaf_targets(schema, [top], [top], baseline.get(top)):
                # v4 already supplies top-level absent, booleans, enums, and ordinary
                # type boundaries. This stream only adds missing root null/cardinality.
                if len(json_path) == 1 and label not in {"nullable-null", "minItems-1", "minItems", "maxItems", "maxItems+1"}:
                    continue
                props = changed_props(baseline, contract, json_path, value, branches)
                yield make_case(contract, contract_index, fixture_index, props, schema_path, json_path, label)


def inventory(manifest: dict[str, Any], fixtures: list[dict[str, Any]], cases: list[dict[str, Any]]) -> dict[str, Any]:
    constraints = Counter()
    for contract in manifest["contracts"]:
        stack = list(contract.get("properties", {}).values())
        while stack:
            schema = stack.pop()
            for key in ("nullable", "enum", "min", "max", "minLength", "maxLength", "minItems", "maxItems"):
                if schema.get(key) is True or (key != "nullable" and key in schema):
                    constraints[key] += 1
            stack.extend(schema.get("properties", {}).values())
            if isinstance(schema.get("items"), dict):
                stack.append(schema["items"])
            stack.extend(schema.get("oneOf", []))
    v4_contracts = {contract["name"] for contract in manifest["contracts"] if contract["name"] in v4.fixture_index_by_name(fixtures)}
    supplemental_contracts = {case["contract"] for case in cases}
    return {
        "caseCount": len(cases),
        "uniqueStableIds": len({case["stableId"] for case in cases}),
        "contractsCovered": len(supplemental_contracts),
        "contractsWithoutSupplementalEligibleBoundary": len(v4_contracts - supplemental_contracts),
        "combinedV4AndSupplementContractsCovered": len(v4_contracts),
        "knownRejectNegativeControls": sum(case["nestedBoundary"]["knownRejectNegativeControl"] for case in cases),
        "actualConstraintCounts": {key: constraints[key] for key in ("nullable", "enum", "min", "max", "minLength", "maxLength", "minItems", "maxItems")},
        "notApplicableConstraintCounts": [key for key in ("nullable", "enum", "min", "max", "minLength", "maxLength", "minItems", "maxItems") if not constraints[key]],
        "sharedArrayProfile": SHARED_ARRAY_PROFILE,
        "unsupportedConstraintsNotInvented": ["multipleOf", "exclusiveMinimum", "exclusiveMaximum", "pattern", "format"],
    }


def load(path: Path) -> Any:
    with gzip.open(path, "rt", encoding="utf-8") as source:
        return json.load(source)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("fixtures", type=Path)
    parser.add_argument("case_output", type=Path)
    parser.add_argument("inventory_output", type=Path)
    args = parser.parse_args()
    cases = list(iter_cases(load(args.manifest), load(args.fixtures)))
    with args.case_output.open("wb") as raw:
        with gzip.GzipFile(fileobj=raw, mode="wb", mtime=0) as compressed:
            with io.TextIOWrapper(compressed, encoding="utf-8") as output:
                for case in cases:
                    output.write(json.dumps(case, sort_keys=True, separators=(",", ":"), ensure_ascii=False) + "\n")
    report = inventory(load(args.manifest), load(args.fixtures), cases)
    report["caseFile"] = str(args.case_output)
    report["dataBytes"] = args.case_output.stat().st_size
    args.inventory_output.write_text(json.dumps(report, sort_keys=True, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
