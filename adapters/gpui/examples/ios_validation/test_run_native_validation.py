import tempfile
import unittest
from pathlib import Path

import run_native_validation as runner


UUID = "12345678-1234-1234-1234-123456789abc".upper()
SELECTED = ["SDUIValidationUITests/testThree", "SDUIValidationUITests/testOne", "SDUIValidationUITests/testTwo"]


class NativeValidationRunnerTests(unittest.TestCase):
    def test_requires_loaded_uuid_before_exact_selected_tests_finish(self):
        lines = [f"SDUI_XCTEST_UUID actual={UUID}\n"]
        for selector in sorted(SELECTED):
            klass, method = selector.split("/")
            lines.extend([f"Test Case '-[{klass} {method}]' started.\n", f"Test Case '-[{klass} {method}]' passed.\n"])
        self.assertEqual(runner.validate_stream(lines, UUID, SELECTED)["count"], 3)
        with self.assertRaisesRegex(ValueError, "loaded XCTest UUID"):
            runner.validate_stream(lines[1:], UUID, SELECTED)
        wrong_uuid = lines.copy()
        wrong_uuid[0] = f"SDUI_XCTEST_UUID actual=87654321-4321-4321-4321-cba987654321 expected={UUID}\n"
        with self.assertRaisesRegex(ValueError, "87654321"):
            runner.validate_stream(wrong_uuid, UUID, SELECTED)
        duplicate = lines + ["Test Case '-[SDUIValidationUITests testOne]' started.\n"]
        with self.assertRaisesRegex(ValueError, "XCTest selectors"):
            runner.validate_stream(duplicate, UUID, SELECTED)
        with self.assertRaisesRegex(ValueError, "XCTest selectors"):
            runner.validate_stream(lines[:-1], UUID, SELECTED)

    def test_skips_are_recorded_without_becoming_finished(self):
        lines = [f"SDUI_XCTEST_UUID actual={UUID}\n"]
        for selector in SELECTED:
            klass, method = selector.split("/")
            outcome = "skipped" if selector.endswith("testTwo") else "passed"
            lines.extend([f"Test Case '-[{klass} {method}]' started.\n", f"Test Case '-[{klass} {method}]' {outcome} (0.1 seconds).\n"])
        result = runner.validate_stream(lines, UUID, SELECTED)
        self.assertEqual(result["count"], 2)
        self.assertEqual(result["skipped"], ["SDUIValidationUITests/testTwo"])

    def test_summary_requires_all_selected_tests_and_no_failures(self):
        summary = {"totalTestCount": 3, "failedTests": 0, "passedTests": 2, "skippedTests": 1, "result": "Passed"}
        runner.validate_summary(summary, SELECTED)
        with self.assertRaisesRegex(ValueError, "total"):
            runner.validate_summary({**summary, "totalTestCount": 2}, SELECTED)

    def test_refuses_existing_output(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "receipt.json"
            path.write_text("old")
            with self.assertRaisesRegex(ValueError, "overwrite"):
                runner.write_new(path, "new")


if __name__ == "__main__":
    unittest.main()
