#!/usr/bin/env python3
"""Generate bounded accepted and rejected property cases for semantic audits."""

import argparse
import copy
import gzip
import json
import sys
from pathlib import Path


GPUI = Path(__file__).resolve().parents[1]
ROOT = GPUI.parents[1]
sys.path.insert(0, str(GPUI / "examples" / "ios_validation"))
import risk_matrix_plan as rp  # noqa: E402


def load_contracts():
    with gzip.open(ROOT / "adapters/gohtmx/catalogue_manifest.json.gz", "rt") as source:
        contracts = json.load(source)["contracts"]
    for name in ("core_contracts.json", "native_contracts.json"):
        contracts.extend(json.loads((GPUI / "src" / name).read_text()))
    return {contract["name"]: contract for contract in contracts}


def load_baselines():
    fixtures = []
    with gzip.open(ROOT / "adapters/gohtmx/testdata/catalogue_fixtures.json.gz", "rt") as source:
        fixtures.extend(json.load(source))
    fixtures.extend(json.loads((GPUI / "examples/ios_validation/native_cases.json").read_text()))
    baselines = {}
    indices = {}
    for index, fixture in enumerate(fixtures):
        root = fixture.get("root", fixture)
        name = root.get("type", fixture.get("name"))
        if name and name not in baselines:
            baselines[name] = root.get("props", {})
            indices[name] = index
    return baselines, indices


def complete_baseline(contract, props):
    result = copy.deepcopy(props)
    for name, schema in contract.get("properties", {}).items():
        if name in result or schema.get("required") is not True:
            continue
        result[name] = copy.deepcopy(schema["default"]) if "default" in schema else rp.valid_sample(schema, None)
    return result


def different(left, right):
    return json.dumps(left, sort_keys=True, separators=(",", ":")) != json.dumps(
        right, sort_keys=True, separators=(",", ":")
    )


def invalid_value(schema):
    if schema.get("oneOf"):
        return {"__invalid_oneof__": True}
    kind = schema.get("type")
    if kind == "string":
        return 123456789
    if kind == "integer":
        return "not-an-integer"
    if kind == "number":
        return "not-a-number"
    if kind == "boolean":
        return "not-a-boolean"
    if kind == "array":
        return {"not": "an-array"}
    if kind == "object":
        return ["not", "an-object"]
    if isinstance(schema.get("enum"), list):
        return "__invalid_enum__"
    return None


def valid_alternative(schema, baseline):
    candidates = list(rp.boundary_values(schema, baseline)) + [rp.valid_sample(schema, baseline)]
    if schema.get("oneOf"):
        for child in schema["oneOf"]:
            candidates.extend(rp.boundary_values(child, baseline))
            candidates.append(rp.valid_sample(child, baseline))
    for value in rp.unique_values(candidates):
        if rp.is_absent(value) or not rp.schema_accepts(schema, value) or not different(value, baseline):
            continue
        return value
    if isinstance(schema.get("enum"), list):
        for value in schema["enum"]:
            if different(value, baseline):
                return value
    kind = schema.get("type")
    if kind == "boolean":
        return not bool(baseline)
    if kind in ("integer", "number"):
        low, high = schema.get("min"), schema.get("max")
        values = [0, 1, -1, 2, 3, 5, 0.5] if kind == "number" else [0, 1, -1, 2, 3, 5, 10]
        for value in values:
            if (low is None or value >= low) and (high is None or value <= high) and different(value, baseline):
                return value
    if kind == "string":
        for value in ("x", "a", "valid", "test", "alt"):
            if rp.schema_accepts(schema, value) and different(value, baseline):
                return value
    if kind == "array":
        if isinstance(baseline, list) and len(baseline) > 1:
            value = list(reversed(baseline))
            if rp.schema_accepts(schema, value):
                return value
        if rp.schema_accepts(schema, []):
            return []
    if kind == "object":
        value = rp.valid_sample(schema, baseline)
        if isinstance(value, dict) and different(value, baseline):
            return value
    return None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--audit-report", type=Path,
                        help="restrict generation to property fields in this semantic audit report")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    contracts = load_contracts()
    baselines, indices = load_baselines()
    if args.audit_report:
        report = json.loads(args.audit_report.read_text())
        pairs = sorted({
            (row["component"], row["field"])
            for row in report["rows"]
            if row.get("kind") == "property" and row.get("status") == "source_backed_static_match"
        })
    else:
        pairs = sorted({
            (name, field)
            for name, contract in contracts.items()
            for field in contract.get("properties", {})
        })
    cases = []
    seen = set()
    problems = []
    for name, field in pairs:
        contract = contracts.get(name)
        if not contract or field not in contract.get("properties", {}):
            problems.append({"reason": "missing_contract_field", "contract": name, "field": field})
            continue
        schema = contract["properties"][field]
        baseline_props = complete_baseline(contract, baselines.get(name, {}))
        baseline = baseline_props.get(field)
        additions = []
        alternative = valid_alternative(schema, baseline)
        if alternative is not None:
            additions.append((alternative, "layoutreview"))
        invalid = invalid_value(schema)
        if invalid is not None and not rp.schema_accepts(schema, invalid) and different(invalid, baseline):
            additions.append((invalid, "reject"))
        elif invalid is None:
            for candidate in rp.boundary_values(schema, baseline):
                if not rp.schema_accepts(schema, candidate) and different(candidate, baseline):
                    additions.append((candidate, "reject"))
                    break
        if not additions:
            problems.append({"reason": "no_distinct_case", "contract": name, "field": field})
            continue
        for value, oracle in additions:
            props = rp.apply_change(baseline_props, field, value)
            case = rp.make_case(name, indices.get(name, 0), props, [field], oracle, [field], "property")
            if case["stableId"] not in seen:
                seen.add(case["stableId"])
                cases.append(case)
    args.output.write_text("".join(json.dumps(case, ensure_ascii=False, separators=(",", ":")) + "\n" for case in cases))
    print(json.dumps({"pairs": len(pairs), "cases": len(cases), "problems": len(problems)}))
    for problem in problems[:20]:
        print(json.dumps(problem))


if __name__ == "__main__":
    main()
