#!/usr/bin/env python3
"""Run unchanged integration tests in one temporary crate to bound linker disk use."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib
import os

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def toml_value(value):
    if isinstance(value, str):
        return json.dumps(value)
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, list):
        return "[" + ", ".join(toml_value(item) for item in value) + "]"
    if isinstance(value, dict):
        return "{ " + ", ".join(f"{key} = {toml_value(item)}" for key, item in value.items()) + " }"
    return str(value)


def prepare(output, reuse_manifest=None):
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text())
    if reuse_manifest:
        suite = reuse_manifest.resolve().parent
        previous = tomllib.loads((suite / "Cargo.toml").read_text())
        if (previous.get("package", {}).get("name") != "elysdui-gpui-validation-suite"
                or Path(previous.get("dependencies", {}).get("elysdui-gpui", {}).get("path", "")).resolve() != ROOT):
            raise RuntimeError("The reusable manifest does not belong to this validation suite")
        base = suite.parents[1]
    else:
        base = Path(tempfile.mkdtemp(prefix="elysdui-gpui-validation-"))
        suite = base / "adapters/gpui"
        suite.mkdir(parents=True)
    # These are the exact fixture roots used by CARGO_MANIFEST_DIR in existing tests.
    for link, target in [(base / "contracts", ROOT.parents[1] / "contracts"),
                         (base / "adapters/gohtmx", ROOT.parent / "gohtmx")]:
        if link.exists() or link.is_symlink():
            if not link.is_symlink() or link.resolve() != target.resolve():
                raise RuntimeError(f"Unexpected existing fixture path: {link}")
        else:
            link.symlink_to(target, target_is_directory=True)
    tests = sorted((ROOT / "tests").glob("*.rs"))
    if not tests:
        raise RuntimeError("integration test inventory is empty")
    modules = []
    for test in tests:
        if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", test.stem):
            raise RuntimeError(f"unsupported test module filename: {test.name}")
        modules.append(f"#[path = {json.dumps(str(test))}]\nmod case_{test.stem};\n")
    (suite / "suite.rs").write_text("\n".join(modules))
    lines = ['[workspace]', '[package]', 'name = "elysdui-gpui-validation-suite"',
             'version = "0.1.0"', 'edition = "2024"', 'rust-version = "1.97"',
             'publish = false', '[lib]', 'path = "suite.rs"', '[features]',
             'default = ["test-support", "diagnostics"]', 'test-support = []',
             'diagnostics = []', '[dependencies]']
    dependencies = {**manifest["dependencies"], **manifest.get("dev-dependencies", {})}
    dependencies["elysdui-gpui"] = {"path": str(ROOT), "features": ["test-support", "diagnostics"]}
    for name, entry in dependencies.items():
        if isinstance(entry, dict) and "path" in entry:
            entry = {**entry, "path": str((ROOT / entry["path"]).resolve())}
        lines.append(f"{name} = {toml_value(entry)}")
    patches = {}
    for source, packages in manifest.get("patch", {}).items():
        patches[source] = {
            name: {**entry, "path": str((ROOT / entry["path"]).resolve())}
            if "path" in entry else entry for name, entry in packages.items()
        }
    # Exercise the same core as the native app, including its accessibility tree.
    native_root = ROOT / "examples" / "ios_validation"
    native_manifest = tomllib.loads((native_root / "Cargo.toml").read_text())
    for source, packages in native_manifest.get("patch", {}).items():
        for name, entry in packages.items():
            entry = {**entry, "path": str((native_root / entry["path"]).resolve())} if "path" in entry else entry
            patches.setdefault(source, {})[name] = entry
    for source, packages in patches.items():
        lines.append(f"[patch.{json.dumps(source)}]")
        for name, entry in packages.items():
            if "path" in entry:
                entry = {**entry, "path": str((ROOT / entry["path"]).resolve())}
            lines.append(f"{name} = {toml_value(entry)}")
    # Bound symbols for the local core and renderer. Debug assertions stay enabled.
    for package in ["gpui-fast", "gpui-base", "ely-gpui-component", "elysdui-gpui", "elysdui-gpui-validation-suite"]:
        lines.extend([f'[profile.test.package."{package}"]', 'debug = 0', 'incremental = false'])
    (suite / "Cargo.toml").write_text("\n".join(lines) + "\n")
    shutil.copy2(ROOT / "Cargo.lock", suite / "Cargo.lock")
    result = {"status": "prepared_not_executed", "originalRoot": str(ROOT),
              "temporaryManifest": str(suite / "Cargo.toml"),
              "integrationModules": {str(test): sha(test) for test in tests},
              "rootLockSha256": sha(ROOT / "Cargo.lock"),
              "dependencyPolicy": "native app patches; host execution does not test iOS-only code",
              "suiteManifestSha256": sha(suite / "Cargo.toml"),
              "suiteSourceSha256": sha(suite / "suite.rs"),
              "limits": "Runs existing integration tests serially; library unit tests run separately. Ignored risk/dispatch tests need explicit execution."}
    output.write_text(json.dumps(result, indent=2) + "\n")
    return suite, result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument("--prepare-only", action="store_true")
    parser.add_argument("--reuse-manifest", type=Path, help="Refresh an existing temporary suite without creating another executable identity")
    parser.add_argument("--risk-cases", type=Path)
    parser.add_argument("--risk-report", type=Path)
    args = parser.parse_args()
    if bool(args.risk_cases) != bool(args.risk_report):
        parser.error("--risk-cases and --risk-report must be supplied together")
    suite, result = prepare(args.report, args.reuse_manifest)
    print(json.dumps({"modules": len(result["integrationModules"]), "manifest": str(suite / "Cargo.toml"), "status": result["status"]}), flush=True)
    if args.prepare_only:
        return
    command = ["rustup", "run", "1.100.1", "cargo", "test", "--manifest-path", str(suite / "Cargo.toml"),
               "--target-dir", os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target")), "--offline", "-j1", "--lib"]
    environment = os.environ.copy()
    environment.setdefault("GPUI_A11Y_ACTIVE", "1")
    if args.risk_cases:
        command += ["case_property_matrix::generated_property_cases_validate_protocol_and_render", "--", "--ignored", "--exact", "--nocapture", "--test-threads=1"]
        environment.update(SDUI_RISK_CASES=str(args.risk_cases.resolve()), SDUI_RISK_REPORT=str(args.risk_report.resolve()))
    else:
        command += ["--", "--test-threads=1"]
    result["command"] = command
    completed = subprocess.run(command, cwd=ROOT, env=environment)
    if completed.returncode == 0 and not args.risk_cases:
        audit = command[:command.index("--")] + [
            "case_dispatch_coverage::catalogue_dispatch_audit_records_every_fixture",
            "--", "--exact", "--ignored", "--test-threads=1"]
        path = args.report.resolve().with_suffix(".dispatch.json")
        environment["SDUI_DISPATCH_REPORT"] = str(path)
        completed = subprocess.run(audit, cwd=ROOT, env=environment)
        result.update(dispatchCommand=audit, dispatchReport=str(path))
        if completed.returncode == 0 and not path.is_file():
            raise RuntimeError("Dispatch audit did not write its report")
    result.update(status="passed" if completed.returncode == 0 else "failed", exitCode=completed.returncode,
                  temporaryLockSha256=sha(suite / "Cargo.lock"))
    args.report.write_text(json.dumps(result, indent=2) + "\n")
    raise SystemExit(completed.returncode)


if __name__ == "__main__":
    main()
