#!/usr/bin/env python3
"""Archive a candidate and verify that subsequent evidence uses the same source."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile

HERE = Path(__file__).resolve().parent
BASE = HERE.parents[4]
IDENTITY = ("sourceFiles", "gitHeads", "toolchain", "nativeTarget",
            "nativeDeployment", "nativeArchitecture")
SUFFIXES = {".rs", ".py", ".m", ".mm", ".h", ".sh", ".toml", ".yml", ".yaml", ".plist"}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def excluded(path):
    return any(part in {"target", "evidence", "patches", "__pycache__"}
               or part.endswith(".xcodeproj") for part in path.parts)


def current_inventory(previous_names):
    names = set(previous_names)
    heads = {}
    for repository in ("elysdui", "ely-gpui-mobile", "gpui-mobile"):
        root = BASE / repository
        heads[repository] = subprocess.check_output(
            ["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()
        for command in (["git", "diff", "--name-only", "HEAD", "-z"],
                        ["git", "ls-files", "--others", "--exclude-standard", "-z"]):
            for raw in subprocess.check_output(command, cwd=root).split(b"\0"):
                if not raw:
                    continue
                relative = Path(raw.decode())
                if repository == "elysdui" and relative.parts[:2] != ("adapters", "gpui"):
                    continue
                if not excluded(relative) and (relative.suffix in SUFFIXES or relative.name == "Cargo.lock"):
                    names.add(f"{repository}/{relative}")
    return names, heads


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--previous", type=Path)
    parser.add_argument("--number", type=int)
    parser.add_argument("--verify", type=Path)
    args = parser.parse_args()
    if args.verify:
        candidate = json.loads(args.verify.read_text())
        names, heads = current_inventory(candidate["sourceFiles"])
        drift = [name for name, digest in candidate["sourceFiles"].items()
                 if not (BASE / name).is_file() or sha(BASE / name) != digest]
        added = sorted(name for name in names - candidate["sourceFiles"].keys()
                       if (BASE / name).is_file())
        head_drift = {name: head for name, head in heads.items()
                      if candidate["gitHeads"].get(name) != head}
        failed = bool(drift or added or head_drift)
        print(json.dumps({"buildId": candidate["buildId"], "sourceDrift": drift,
                          "addedSourceFiles": added, "gitHeadDrift": head_drift,
                          "status": "failed" if failed else "passed"}))
        raise SystemExit(failed)
    if not args.previous or not args.number:
        parser.error("--previous and --number are required when freezing")
    previous = json.loads(args.previous.read_text())
    names, heads = current_inventory(previous["sourceFiles"])
    files = {name: sha(BASE / name) for name in sorted(names)
             if (BASE / name).is_file() and not excluded(Path(name))}
    identity = {key: previous[key] for key in IDENTITY}
    identity.update(sourceFiles=files, gitHeads=heads)
    digest = hashlib.sha256(json.dumps(identity, sort_keys=True, separators=(",", ":")).encode()).hexdigest()[:16]
    build = f"source{args.number}-{digest}"
    destination = HERE / "evidence" / f"source{args.number}-candidate.json"
    archive = destination.with_suffix(".tar.gz")
    if destination.exists() or archive.exists():
        raise RuntimeError("Candidate output already exists; use a new number")
    with tarfile.open(archive, "w:gz") as tar:
        for name in files:
            tar.add(BASE / name, arcname=name, recursive=False)
    candidate = {**identity, "buildId": build, "archive": archive.name,
                 "archiveSha256": sha(archive), "scope": previous["scope"],
                 "status": "frozen_not_verified"}
    destination.write_text(json.dumps(candidate, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"buildId": build, "sourceFiles": len(files), "candidate": str(destination)}))


if __name__ == "__main__":
    main()
