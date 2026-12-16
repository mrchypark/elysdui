"""Compare locked, compiled Rust component APIs with SDUI contract names."""
import gzip
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def inventory(doc):
    index = doc["index"]
    for item in index.values():
        struct = item["inner"].get("struct")
        if not struct or item["crate_id"] or item["visibility"] != "public":
            continue
        impls = [index[str(i)]["inner"]["impl"] for i in struct["impls"]]
        traits = {i["trait"]["path"].split("::")[-1] for i in impls
                  if i["trait"] and not i["blanket_impl"]}
        if not traits.intersection({"Render", "RenderOnce", "Element", "IntoElement"}):
            continue
        names = set()
        for impl in impls:
            if impl["trait"]:
                continue
            for member in impl["items"]:
                method = index[str(member)]
                fun = method["inner"].get("function")
                if fun and method["visibility"] == "public":
                    names.add(method["name"])
        yield "::".join(doc["paths"][str(item["id"])]["path"]), sorted(names)


def key(name):
    return re.sub("[^a-z0-9]", "", name.lower())


def audit(folder):
    with gzip.open(ROOT.parent / "gohtmx/catalogue_manifest.json.gz") as file:
        contracts = json.load(file)["contracts"]
    contracts += json.loads((ROOT / "src/core_contracts.json").read_text())
    contracts += json.loads((ROOT / "src/native_contracts.json").read_text())
    result = {}
    for crate in ("ely_gpui_component", "gpui_component", "gpui_kit"):
        doc = json.loads((folder / (crate + ".json")).read_text())
        for path, methods in inventory(doc):
            name = key(path.split("::")[-1])
            matches = [c for c in contracts if name in {
                key(c["name"].split("/")[-1]), key(c.get("primary", ""))}]
            keys = {key(field) for c in matches for field in
                    [*c.get("properties", {}), *c.get("events", [])]}
            result[path] = {
                "contracts": sorted(c["name"] for c in matches),
                "methods": methods,
                "unmatched": [m for m in methods if key(m.removeprefix("on_")) not in keys],
            }
    return result


if __name__ == "__main__":
    rows = audit(Path(sys.argv[1]))
    if not all(any(path.startswith(crate + "::") for path in rows)
               for crate in ("ely_gpui_component", "gpui_component")):
        raise SystemExit("Missing Ely or Kit component inventory")
    print("{")
    print(",\n".join("  " + json.dumps(path) + ": " + json.dumps(rows[path], sort_keys=True)
                     for path in sorted(rows)))
    print("}")
