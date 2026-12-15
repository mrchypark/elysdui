#!/usr/bin/env python3
"""Stream a deterministic, risk-based validation matrix from catalogue inputs."""

from __future__ import annotations

import argparse
import copy
import gzip
import hashlib
import json
import re
from collections.abc import Iterator
from pathlib import Path
from typing import Any

from capture_matrix import SIZE_POINTS

ABSENT = {"$state": "absent"}
RISK_FLAGS = ("disabled", "readonly", "required", "autofocus", "hidden")
DEFAULT_ENVIRONMENT = {"font": "large", "width": "default", "appearance": "light", "reduceMotion": False}


def load_gzip_json(path: Path) -> Any:
    with gzip.open(path, "rt", encoding="utf-8") as source:
        return json.load(source)


def fixture_index_by_name(fixtures: list[dict[str, Any]]) -> dict[str, int]:
    """Use the first catalogue fixture as each contract's deterministic baseline."""
    result: dict[str, int] = {}
    for index, fixture in enumerate(fixtures):
        result.setdefault(fixture["name"], index)
    return result


def property_path(contract_index: int, name: str) -> str:
    return f"contracts[{contract_index}].properties.{name}"


def is_absent(value: Any) -> bool:
    return value == ABSENT


def required_object(schema: dict[str, Any]) -> dict[str, Any]:
    value: dict[str, Any] = {}
    properties = schema.get("properties", {})
    required = schema.get("required", [])
    names = required if isinstance(required, list) else []
    names = set(names) | {name for name, child in properties.items() if child.get("required") is True}
    for name in sorted(names):
        child = properties.get(name, {})
        value[name] = valid_sample(child, None)
    return value


def valid_sample(schema: dict[str, Any], baseline: Any) -> Any:
    if baseline is not None:
        return copy.deepcopy(baseline)
    if schema.get("oneOf"):
        return valid_sample(schema["oneOf"][0], None)
    if schema.get("enum"):
        return copy.deepcopy(schema["enum"][0])
    kind = schema.get("type")
    if kind == "string":
        return "x"
    if kind in ("integer", "number"):
        return schema.get("min", 0)
    if kind == "array":
        return [valid_sample(schema.get("items", {}), None)]
    if kind == "object":
        return required_object(schema)
    if kind == "boolean":
        return False
    values = schema.get("enum")
    return copy.deepcopy(values[0]) if values else None


def boundary_values(schema: dict[str, Any], baseline: Any) -> list[Any]:
    """Return typed representatives; wrong-type values deliberately test rejection."""
    if schema.get("oneOf"):
        return list(unique_values([value for child in schema["oneOf"] for value in boundary_values(child, baseline)]))
    kind = schema.get("type")
    if kind == "string":
        values: list[Any] = [ABSENT, "", "a", "é", "😀"]
        if isinstance(schema.get("minLength"), int):
            values.append("a" * schema["minLength"])
        if isinstance(schema.get("maxLength"), int):
            values.extend(["a" * schema["maxLength"], "a" * (schema["maxLength"] + 1)])
        return values + [0]
    if kind in ("integer", "number"):
        values = [ABSENT, -1, 0, 1]
        for key, delta in (("min", -1), ("min", 0), ("max", 0), ("max", 1)):
            if isinstance(schema.get(key), (int, float)):
                values.append(schema[key] + delta)
        return values + ["not-a-number"]
    if kind == "array":
        sample = valid_sample(schema.get("items", {}), baseline[0] if isinstance(baseline, list) and baseline else None)
        return [ABSENT, [], [sample], {}]
    if kind == "object":
        return [ABSENT, required_object(schema), valid_sample(schema, baseline), []]
    return [ABSENT]


def oracle_for(schema: dict[str, Any], value: Any) -> str:
    if is_absent(value):
        return "reject" if schema.get("required") is True and "default" not in schema else "layoutreview"
    return "layoutreview" if schema_accepts(schema, value) else "reject"


def schema_accepts(schema: dict[str, Any], value: Any) -> bool:
    """Classify planned boundary inputs from the declared recursive contract."""
    if value is None:
        return schema.get("nullable") is True
    if schema.get("oneOf"):
        return sum(schema_accepts(child, value) for child in schema["oneOf"]) == 1
    kind = schema.get("type")
    if kind == "string":
        invalid = not isinstance(value, str) or (isinstance(schema.get("minLength"), int) and len(value) < schema["minLength"]) or (isinstance(schema.get("maxLength"), int) and len(value) > schema["maxLength"])
        if not invalid:
            invalid = (bool(schema.get("enum")) and value not in schema["enum"]) or (schema.get("format") in ("field-name", "identifier", "action") and re.fullmatch(r"[A-Za-z][A-Za-z0-9_.-]{0,127}", value) is None)
    elif kind == "boolean":
        invalid = not isinstance(value, bool)
    elif kind == "integer":
        invalid = isinstance(value, bool) or not isinstance(value, int)
    elif kind == "number":
        invalid = isinstance(value, bool) or not isinstance(value, (int, float))
    elif kind == "array":
        invalid = not isinstance(value, list) or any(not schema_accepts(schema.get("items", {}), child) for child in value)
    elif kind == "object":
        if not isinstance(value, dict):
            return False
        properties = schema.get("properties", {})
        required = schema.get("required", [])
        names = set(required if isinstance(required, list) else []) | {name for name, child in properties.items() if child.get("required") is True and "default" not in child}
        invalid = not names <= value.keys()
        for name, child in value.items():
            child_schema = properties.get(name, schema.get("additionalProperties"))
            if name.lower() in ("constructor", "prototype", "__proto__") or not isinstance(child_schema, dict) or not schema_accepts(child_schema, child):
                invalid = True
    else:
        invalid = True
    if kind in ("integer", "number") and not invalid:
        invalid = ("min" in schema and value < schema["min"]) or ("max" in schema and value > schema["max"])
    if kind == "array" and not invalid:
        invalid = ("minItems" in schema and len(value) < schema["minItems"]) or ("maxItems" in schema and len(value) > schema["maxItems"])
    return not invalid


def apply_change(baseline: dict[str, Any], key: str, value: Any) -> dict[str, Any]:
    props = copy.deepcopy(baseline)
    if is_absent(value):
        props.pop(key, None)
    else:
        props[key] = copy.deepcopy(value)
    return props


def unique_values(values: list[Any]) -> Iterator[Any]:
    seen: set[str] = set()
    for value in values:
        marker = json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        if marker not in seen:
            seen.add(marker)
            yield value


def stable_id(case: dict[str, Any]) -> str:
    payload = json.dumps(case, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()
    return "risk-" + hashlib.sha256(payload).hexdigest()[:16]


def make_case(contract: str, fixture_index: int, props: dict[str, Any], changed: list[str], oracle: str, paths: list[str], kind: str, environment: dict[str, Any] | None = None) -> dict[str, Any]:
    case = {"contract": contract, "baselineFixtureIndex": fixture_index, "actualProps": props,
            "changedKeys": sorted(changed), "expectedOracleCategory": oracle,
            "sourceContractPaths": paths, "kind": kind, "environment": environment or DEFAULT_ENVIRONMENT}
    case["stableId"] = stable_id(case)
    return case


def contract_cases(contract: dict[str, Any], contract_index: int, fixture_index: int, baseline: dict[str, Any]) -> Iterator[dict[str, Any]]:
    properties = contract.get("properties", {})
    name = contract["name"]
    yield make_case(name, fixture_index, copy.deepcopy(baseline), [], "exact-result-required", [], "baseline")
    for key, schema in sorted(properties.items()):
        values = [ABSENT, False, True] if schema.get("type") == "boolean" else ([ABSENT, *schema["enum"]] if isinstance(schema.get("enum"), list) else boundary_values(schema, baseline.get(key)))
        for value in unique_values(values):
            props = apply_change(baseline, key, value)
            # The baseline itself covers its current value; variants must change one property.
            if props != baseline:
                yield make_case(name, fixture_index, props, [key], oracle_for(schema, value), [property_path(contract_index, key)], "property")
    flags = [key for key in RISK_FLAGS if properties.get(key, {}).get("type") == "boolean"]
    for bits in range(1 << len(flags)):
        changes = {key: bool(bits & (1 << offset)) for offset, key in enumerate(flags)}
        if bits == 0:
            continue
        props = copy.deepcopy(baseline)
        props.update(changes)
        yield make_case(name, fixture_index, props, list(changes), "inert" if changes.get("disabled") or changes.get("hidden") else "layoutreview", [property_path(contract_index, key) for key in changes], "high-risk-tuple")


def environment_cases(contract: dict[str, Any], contract_index: int, fixture_index: int, baseline: dict[str, Any]) -> Iterator[dict[str, Any]]:
    name = contract["name"]
    path = [f"contracts[{contract_index}]"]
    seen: set[str] = set()
    environments = [{**DEFAULT_ENVIRONMENT, "font": font} for font in SIZE_POINTS]
    environments += [{**DEFAULT_ENVIRONMENT, "width": width} for width in ("narrow", "wide")]
    environments += [{**DEFAULT_ENVIRONMENT, "appearance": appearance} for appearance in ("light", "dark")]
    environments += [{**DEFAULT_ENVIRONMENT, "reduceMotion": motion} for motion in (False, True)]
    environments += [{**DEFAULT_ENVIRONMENT, "width": width, "appearance": appearance, "reduceMotion": motion}
                     for width in ("narrow", "wide") for appearance in ("light", "dark") for motion in (False, True)]
    for environment in environments:
        key = json.dumps(environment, sort_keys=True)
        if key not in seen:
            seen.add(key)
            yield make_case(name, fixture_index, copy.deepcopy(baseline), [], "layoutreview", path, "environment", environment)


def iter_cases(manifest: dict[str, Any], fixtures: list[dict[str, Any]]) -> Iterator[dict[str, Any]]:
    indices = fixture_index_by_name(fixtures)
    for contract_index, contract in enumerate(manifest["contracts"]):
        fixture_index = indices.get(contract["name"])
        if fixture_index is None:
            continue
        baseline = copy.deepcopy(fixtures[fixture_index].get("props", {}))
        yield from contract_cases(contract, contract_index, fixture_index, baseline)
        yield from environment_cases(contract, contract_index, fixture_index, baseline)


def inventory(manifest: dict[str, Any], fixtures: list[dict[str, Any]]) -> dict[str, Any]:
    indices = fixture_index_by_name(fixtures)
    totals = {"baseline": 0, "environment": 0, "high-risk-tuple": 0, "property": 0}
    for contract in manifest["contracts"]:
        fixture_index = indices.get(contract["name"])
        if fixture_index is None:
            continue
        baseline = fixtures[fixture_index].get("props", {})
        totals["baseline"] += 1
        totals["environment"] += 22
        flags = [key for key in RISK_FLAGS if contract.get("properties", {}).get(key, {}).get("type") == "boolean"]
        totals["high-risk-tuple"] += (1 << len(flags)) - 1
        for key, schema in contract.get("properties", {}).items():
            values = [ABSENT, False, True] if schema.get("type") == "boolean" else ([ABSENT, *schema["enum"]] if isinstance(schema.get("enum"), list) else boundary_values(schema, baseline.get(key)))
            for value in unique_values(values):
                same = key not in baseline if is_absent(value) else baseline.get(key, object()) == value
                totals["property"] += not same
    count = sum(totals.values())
    return {"contractCount": len(manifest["contracts"]), "fixtureCount": len(fixtures), "caseCount": count,
            "byKind": dict(sorted(totals.items())),
            "fonts": list(SIZE_POINTS), "environmentPolicy": "all fonts plus width, appearance, reduced-motion, and risk-pair coverage; not Cartesian",
            "streaming": "Use --stream with a positive --limit to emit bounded JSONL cases."}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("fixtures", type=Path)
    parser.add_argument("--stream", action="store_true")
    parser.add_argument("--limit", type=int, default=0)
    args = parser.parse_args()
    manifest, fixtures = load_gzip_json(args.manifest), load_gzip_json(args.fixtures)
    if not args.stream:
        print(json.dumps(inventory(manifest, fixtures), sort_keys=True, separators=(",", ":")))
        return
    if args.limit < 1:
        parser.error("--stream requires a positive --limit")
    for _, case in zip(range(args.limit), iter_cases(manifest, fixtures)):
        print(json.dumps(case, sort_keys=True, separators=(",", ":"), ensure_ascii=False))


if __name__ == "__main__":
    main()
