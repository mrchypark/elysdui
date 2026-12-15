#!/usr/bin/env python3
"""Create a finite iOS validation plan without materializing its cases."""

from __future__ import annotations

import argparse
import gzip
import itertools
import json
from collections.abc import Iterator
from pathlib import Path
from typing import Any

from capture_matrix import SIZE_POINTS

ABSENT = {"$state": "absent"}
SUPPORTED_CONTENT_SIZES = tuple(SIZE_POINTS)
ENVIRONMENTS = {
    "contentSize": SUPPORTED_CONTENT_SIZES,
    "appearance": ("light", "dark"),
    "orientation": ("portrait", "landscape"),
    "reduceMotion": (False, True),
    "device": ("iPhone", "iPad"),
}
GAPS = {
    "needsDedicatedChecks": ["permission allow, deny, limited, and cancel flows", "hardware keyboard timing", "selection handles and copy/paste menu"],
    "hardwareLimited": ["physical-camera capture completion"],
    "unsupported": ["unbounded values require boundary representatives", "exotic JavaScript v-regexp syntax"],
}
CAPTURE_STATUS = "captured_pending_visual_review"


def load_manifest(path: Path) -> dict[str, Any]:
    with gzip.open(path, "rt", encoding="utf-8") as source:
        return json.load(source)


def finite_domain(schema: dict[str, Any]) -> list[Any] | None:
    if schema.get("type") == "boolean":
        return [ABSENT, False, True]
    values = schema.get("enum")
    if isinstance(values, list):
        return [ABSENT, *values]
    return None


def boundaries(schema: dict[str, Any]) -> list[dict[str, Any]]:
    kind = schema.get("type", "unknown")
    if kind == "string":
        values: list[Any] = [ABSENT, "", "a", "é", "😀"]
        if isinstance(schema.get("maxLength"), int):
            n = schema["maxLength"]
            values.extend(["a" * n, "a" * (n + 1)])
        return [{"kind": kind, "values": values}]
    if kind in ("integer", "number"):
        values: list[Any] = [ABSENT, -1, 0, 1]
        for key, delta in (("min", -1), ("max", 1)):
            value = schema.get(key)
            if isinstance(value, (int, float)):
                values.extend([value + delta, value])
        return [{"kind": kind, "values": values}]
    if kind == "array":
        return [{"kind": kind, "values": [ABSENT, [], ["<one item>"]], "items": describe(schema.get("items", {}))}]
    if kind == "object":
        return [{"kind": kind, "values": [ABSENT, {}], "properties": describe_properties(schema.get("properties", {}))}]
    return [{"kind": kind, "values": [ABSENT]}]


def describe(schema: dict[str, Any]) -> dict[str, Any]:
    domain = finite_domain(schema)
    if domain is not None:
        return {"finiteDomain": domain}
    return {"unbounded": boundaries(schema)}


def describe_properties(properties: dict[str, Any]) -> dict[str, dict[str, Any]]:
    return {name: describe(schema) for name, schema in sorted(properties.items())}


def finite_axes(properties: dict[str, Any]) -> list[tuple[str, list[Any]]]:
    """Only top-level finite properties form the lower-bound Cartesian plan."""
    axes = []
    for name, schema in sorted(properties.items()):
        domain = finite_domain(schema)
        if domain is not None:
            axes.append((name, domain))
    return axes


def product_size(axes: list[tuple[str, list[Any]]]) -> int:
    result = 1
    for _, domain in axes:
        result *= len(domain)
    return result


def contract_plan(contract: dict[str, Any]) -> dict[str, Any]:
    properties = contract.get("properties", {})
    axes = finite_axes(properties)
    finite = product_size(axes)
    environment = product_size(list(ENVIRONMENTS.items()))
    return {
        "contract": contract["name"],
        "propertyDomains": describe_properties(properties),
        "finiteAxes": [{"path": path, "domain": values} for path, values in axes],
        "finiteCombinations": finite,
        "environmentCombinations": environment,
        "fullCaseCount": finite * environment,
    }


def plan(manifest: dict[str, Any]) -> dict[str, Any]:
    contracts = [contract_plan(c) for c in manifest["contracts"]]
    finite = sum(contract["finiteCombinations"] for contract in contracts)
    environment = product_size(list(ENVIRONMENTS.items()))
    return {
        "contractCount": len(contracts),
        "environmentDomains": ENVIRONMENTS,
        "environmentCombinations": environment,
        "finiteCombinationLowerBound": finite,
        "fullCaseLowerBound": finite * environment,
        "contracts": contracts,
        "gaps": GAPS,
        "captureStatus": CAPTURE_STATUS,
        "exclusionPolicy": "No finite combinations are removed unless the manifest explicitly encodes the impossibility.",
        "streaming": "Use iter_case_batches; no plan rows are materialized.",
    }


def iter_case_batches(contract: dict[str, Any], batch_size: int) -> Iterator[list[dict[str, Any]]]:
    """Yield complete Cartesian cases in bounded batches for a later executor."""
    if batch_size < 1:
        raise ValueError("batch_size must be positive")
    property_axes = finite_axes(contract.get("properties", {}))
    axes = property_axes + list(ENVIRONMENTS.items())
    domains = [domain for _, domain in axes]
    batch: list[dict[str, Any]] = []
    for values in itertools.product(*domains):
        property_count = len(property_axes)
        batch.append({
            "contract": contract["name"],
            "properties": dict(zip((name for name, _ in property_axes), values[:property_count])),
            "environment": dict(zip(ENVIRONMENTS, values[property_count:])),
        })
        if len(batch) == batch_size:
            yield batch
            batch = []
    if batch:
        yield batch


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--contract")
    parser.add_argument("--stream", action="store_true")
    parser.add_argument("--limit", type=int, default=0, help="Required positive case limit for --stream")
    parser.add_argument("--batch-size", type=int, default=100)
    args = parser.parse_args()
    manifest = load_manifest(args.manifest)
    contracts = [c for c in manifest["contracts"] if not args.contract or c["name"] == args.contract]
    if args.contract and not contracts:
        raise SystemExit(f"unknown contract: {args.contract}")
    if not args.stream:
        result = plan({**manifest, "contracts": contracts})
        print(json.dumps(result, separators=(",", ":"), sort_keys=True))
        return
    if args.limit < 1:
        raise SystemExit("--stream requires a positive --limit")
    emitted = 0
    for contract in contracts:
        for batch in iter_case_batches(contract, args.batch_size):
            remaining = args.limit - emitted
            if remaining <= 0:
                return
            print(json.dumps(batch[:remaining], separators=(",", ":"), sort_keys=True))
            emitted += min(len(batch), remaining)


if __name__ == "__main__":
    main()
