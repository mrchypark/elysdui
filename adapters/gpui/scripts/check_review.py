"""Check reviewed evidence and emit per-contract method candidates."""
import gzip
import json
import re
from pathlib import Path

from audit_api import ROOT, key


def verify_routes():
    # A missing guard entry silently bypasses a specific renderer.
    for folder in ["catalogue", "catalogue_ext/commerce_comms",
                   "catalogue_ext/remaining_aliases", "catalogue_ext/ui_foundations"]:
        for path in (ROOT / "src" / folder).glob("*.rs"):
            if "let el: AnyElement = match kind {" not in path.read_text():
                continue
            source = path.read_text()
            guard = source.split("if !matches!(", 1)[1].split(") {", 1)[0]
            arms = source.split("let el: AnyElement = match kind {", 1)[1]
            indent = 12 if folder == "catalogue" else 8
            patterns = re.findall(r'^ {%d}(?:\| )?"[^"]+"(?: \| "[^"]+")*' % indent, arms, re.M)
            labels = re.findall(r'"([^"]+)"', " ".join(patterns))
            actual = set(re.findall(r'"([^"]+)"', guard))
            if actual != set(labels):
                raise SystemExit(f"{path}: check guard {actual ^ set(labels)}")


def main():
    scripts = Path(__file__).parent
    baseline = json.loads((scripts / "api-baseline.json").read_text())
    review = json.loads((scripts / "api-review.json").read_text())
    missing = {name for name, row in baseline.items() if not row["contracts"]}
    if missing != review.keys():
        raise SystemExit(f"Update API review for {missing ^ review.keys()}")
    with gzip.open(ROOT.parent / "gohtmx/catalogue_manifest.json.gz") as file:
        rows = json.load(file)["contracts"]
    rows += json.loads((ROOT / "src/core_contracts.json").read_text())
    contracts = {c["name"]: c for c in rows}
    verify_routes()
    for path, row in baseline.items():
        evidence = review.get(path, {})
        status = evidence.get("status", "name_candidate")
        if evidence:
            if status not in {"direct", "alternative", "part", "unmapped"} or not evidence["behavior"]:
                raise SystemExit(f"Missing decision for {path}")
            if status == "direct":
                symbol = path.split("::")[-1] + "::"
                if not evidence["files"] or not evidence["contracts"]:
                    raise SystemExit(f"Missing renderer for {path}")
                for file in evidence["files"]:
                    if symbol not in (ROOT / file).read_text():
                        raise SystemExit(f"Check {symbol} in {file}")
        for name in row["contracts"] or evidence.get("contracts") or [None]:
            contract = contracts[name] if name else {}
            props = contract.get("properties", {})
            events = contract.get("events", [])
            for method in row["methods"]:
                callback = method.startswith("on_")
                fields = events if callback else props
                candidates = [f for f in fields if key(f) == key(method.removeprefix("on_"))]
                print(json.dumps(dict(path=path, contract=name, status=status, method=method,
                                      kind="callback" if callback else "method",
                                      candidates=candidates, behavior=evidence.get("behavior")),
                                 ensure_ascii=False))


if __name__ == "__main__":
    main()
