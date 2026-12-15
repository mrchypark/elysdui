#!/usr/bin/env python3
"""Run selected XCTest methods only after proving the installed runner is current."""
import argparse
from collections import Counter
import hashlib
import json
import plistlib
import re
import subprocess
import sys
from pathlib import Path


UUID = re.compile(r"[0-9A-Fa-f]{8}-(?:[0-9A-Fa-f]{4}-){3}[0-9A-Fa-f]{12}")
LOADED_UUID = re.compile(r"SDUI_XCTEST_UUID actual=(" + UUID.pattern + r")")
METHOD = re.compile(r"-\[([^ ]+) ([^]]+)\]")


def sha256(path):
    return hashlib.file_digest(path.open("rb"), "sha256").hexdigest()


def write_new(path, value, binary=False):
    if path.exists():
        raise ValueError(f"refusing to overwrite existing output: {path}")
    with path.open("xb") as output:
        output.write(value if binary else value.encode())


def plugin_paths(xctestrun, target):
    root = xctestrun.parent
    host = Path(target["TestHostPath"].replace("__TESTROOT__", str(root)))
    bundle = Path(target["TestBundlePath"].replace("__TESTHOST__", str(host)))
    executable = plistlib.load((bundle / "Info.plist").open("rb"))["CFBundleExecutable"]
    return host, bundle / executable


def mach_uuid(path):
    output = subprocess.check_output(["dwarfdump", "--uuid", str(path)], text=True)
    match = UUID.search(output)
    if not match:
        raise ValueError(f"no Mach UUID in {path}")
    return match.group(0).upper()


def method_inventory(plugin):
    output = subprocess.check_output(["nm", "-nm", str(plugin)], text=True, stderr=subprocess.STDOUT)
    return {f"{match.group(1)}/{match.group(2)}" for match in METHOD.finditer(output)}


def require_environment(target, expected_build, expected_uuid):
    for key in ("EnvironmentVariables", "TestingEnvironmentVariables"):
        environment = target.get(key, {})
        if environment.get("SDUI_EXPECTED_BUILD_ID") != expected_build:
            raise ValueError(f"{key} lacks expected SDUI_EXPECTED_BUILD_ID")
        environment["SDUI_XCTEST_UUID"] = expected_uuid
        target[key] = environment


def validate_stream(lines, expected_uuid, selected):
    marker = None
    started, finished, skipped = [], [], []
    for line in lines:
        if "SDUI_XCTEST_UUID" in line:
            actual = LOADED_UUID.search(line)
            marker = actual.group(1).upper() if actual else "invalid"
        match = METHOD.search(line)
        if not match:
            continue
        selector = f"{match.group(1)}/{match.group(2)}"
        if "Test Case" in line and " started." in line:
            if marker != expected_uuid:
                raise ValueError(f"loaded XCTest UUID {marker or 'missing'} before {selector}")
            started.append(selector)
        elif "Test Case" in line and (" passed" in line or " failed" in line):
            finished.append(selector)
        elif "Test Case" in line and " skipped" in line:
            skipped.append(selector)
    if marker != expected_uuid:
        raise ValueError(f"loaded XCTest UUID {marker or 'missing'}")
    if Counter(started) != Counter(selected) or Counter(finished + skipped) != Counter(selected):
        raise ValueError(f"XCTest selectors started={started} finished={finished} skipped={skipped} expected={selected}")
    return {"started": started, "finished": finished, "skipped": skipped, "count": len(finished)}


def validate_summary(summary, selected):
    counts = ("totalTestCount", "failedTests", "passedTests", "skippedTests")
    if not all(isinstance(summary.get(key), int) for key in counts) or not isinstance(summary.get("result"), str):
        raise ValueError("xcresult summary is not recognized")
    if summary["totalTestCount"] != len(selected):
        raise ValueError(f"xcresult total {summary['totalTestCount']} does not match {len(selected)} selected tests")
    if summary["failedTests"] != 0 or summary["result"] != "Passed":
        raise ValueError(f"xcresult result={summary['result']} failedTests={summary['failedTests']}")
    if summary["passedTests"] + summary["failedTests"] + summary["skippedTests"] != summary["totalTestCount"]:
        raise ValueError("xcresult summary counts do not reconcile")


def installed_plugin(device, bundle_id, host, plugin):
    found = subprocess.run(["xcrun", "simctl", "get_app_container", device, bundle_id, "app"], text=True, capture_output=True)
    if found.returncode == 0:
        subprocess.run(["xcrun", "simctl", "terminate", device, bundle_id], text=True, capture_output=True)
        subprocess.run(["xcrun", "simctl", "uninstall", device, bundle_id], text=True, check=True)
    subprocess.run(["xcrun", "simctl", "install", device, str(host)], text=True, check=True)
    return Path(subprocess.check_output(["xcrun", "simctl", "get_app_container", device, bundle_id, "app"], text=True).strip()) / plugin.relative_to(host)


def xcresult_summary(path):
    if not path.exists():
        return {"error": "result bundle was not created"}
    result = subprocess.run(["xcrun", "xcresulttool", "get", "test-results", "summary", "--path", str(path)], text=True, capture_output=True)
    if result.returncode:
        return {"error": result.stderr.strip()}
    try:
        return json.loads(result.stdout)
    except json.JSONDecodeError:
        return {"raw": result.stdout.strip()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--xctestrun", type=Path, required=True)
    parser.add_argument("--prepared-xctestrun", type=Path, required=True)
    parser.add_argument("--device", required=True)
    parser.add_argument("--expected-app-build-id", required=True)
    parser.add_argument("--test", action="append", required=True, dest="tests")
    parser.add_argument("--result-bundle", type=Path, required=True)
    parser.add_argument("--log", type=Path, required=True)
    parser.add_argument("--receipt", type=Path, required=True)
    args = parser.parse_args()
    for path in (args.prepared_xctestrun, args.result_bundle, args.log, args.receipt):
        if path.exists():
            parser.error(f"refusing to overwrite existing output: {path}")
    receipt = {"xctestrun": str(args.xctestrun), "device": args.device, "selected": args.tests}
    try:
        plan = plistlib.load(args.xctestrun.open("rb"))
        targets = [(name, value) for name, value in plan.items() if isinstance(value, dict) and value.get("IsUITestBundle")]
        if len(targets) != 1:
            raise ValueError("xctestrun must contain exactly one UI-test target")
        name, target = targets[0]
        host, plugin = plugin_paths(args.xctestrun, target)
        inventory = method_inventory(plugin)
        if len(set(args.tests)) != len(args.tests) or any(test not in inventory for test in args.tests):
            raise ValueError("selected test is absent from the current XCTest bundle inventory")
        uuid = mach_uuid(plugin)
        require_environment(target, args.expected_app_build_id, uuid)
        target["OnlyTestIdentifiers"] = args.tests
        plan[name] = target
        write_new(args.prepared_xctestrun, plistlib.dumps(plan, fmt=plistlib.FMT_XML), binary=True)
        installed = installed_plugin(args.device, target["TestHostBundleIdentifier"], host, plugin)
        receipt.update(productMachSha256=sha256(plugin), installedMachSha256=sha256(installed), expectedMachUUID=uuid)
        if receipt["productMachSha256"] != receipt["installedMachSha256"]:
            raise ValueError("installed XCTest Mach-O SHA-256 differs from the product")
        command = ["xcodebuild", "test-without-building", "-xctestrun", str(args.prepared_xctestrun), "-destination", f"platform=iOS Simulator,id={args.device}", "-parallel-testing-enabled", "NO", "-collect-test-diagnostics", "never", "-resultBundlePath", str(args.result_bundle)]
        with args.log.open("x") as log:
            process = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            lines, loaded_uuid, stream_error = [], None, None
            for line in process.stdout:
                log.write(line); log.flush(); sys.stdout.write(line); sys.stdout.flush(); lines.append(line)
                if "SDUI_XCTEST_UUID" in line:
                    match = LOADED_UUID.search(line)
                    loaded_uuid = match.group(1).upper() if match else "invalid"
                if "Test Case" in line and " started." in line and loaded_uuid != uuid and stream_error is None:
                    stream_error = f"loaded XCTest UUID {loaded_uuid or 'missing'} before first test"
                    process.terminate()
            receipt["exitCode"] = process.wait()
            receipt["xcresultSummary"] = xcresult_summary(args.result_bundle)
            receipt.update(**validate_stream(lines, uuid, args.tests))
            validate_summary(receipt["xcresultSummary"], args.tests)
            if stream_error:
                raise ValueError(stream_error)
        if receipt["exitCode"]:
            raise RuntimeError(f"xcodebuild exited {receipt['exitCode']}")
    except Exception as error:
        receipt["error"] = str(error)
        write_new(args.receipt, json.dumps(receipt, indent=2, sort_keys=True) + "\n")
        print(error, file=sys.stderr)
        return 1
    write_new(args.receipt, json.dumps(receipt, indent=2, sort_keys=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
