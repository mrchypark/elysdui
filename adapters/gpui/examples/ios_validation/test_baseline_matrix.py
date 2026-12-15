import json
from pathlib import Path
import tempfile
import unittest
from types import SimpleNamespace
from run_baseline_matrix import capture_command, completed_batch, header_counters, rows_match_build


class BaselineRecoveryTests(unittest.TestCase):
    def test_observed_ocr_separator_variant_preserves_exact_counter_digits(self):
        self.assertEqual(header_counters(["17 | 2181 • account/SessionList"]), ["17"])
        self.assertEqual(header_counters(["17 / 2181 • account/SessionList"]), ["17"])
        self.assertEqual(header_counters(["17 / 218l • account/SessionList"]), [])

    def test_completed_retry_is_reused_without_replacing_partial_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory) / "batch-0000-0002"
            base.mkdir()
            (base / "capture.mov").write_bytes(b"partial recording")
            retry = base.with_name(base.name + "-attempt-1")
            retry.mkdir()
            marker = retry / "batch-complete.json"
            marker.write_text(json.dumps({"fixtures_captured": 2, "rows": [{"fixture_index": 0}, {"fixture_index": 1}]}))
            self.assertEqual(completed_batch(base, 0, 2), retry)
            self.assertEqual((base / "capture.mov").read_bytes(), b"partial recording")
            self.assertIsNone(completed_batch(base, 0, 3))

    def test_candidate_reuse_requires_matching_build_id_for_every_saved_state(self):
        with tempfile.TemporaryDirectory() as directory:
            batch = Path(directory) / "batch-0000-0002"
            batch.mkdir()
            rows = [
                {"fixture_index": 0, "state": {"build_id": "candidate34"},
                 "page_states": [{"build_id": "candidate34"}]},
                {"fixture_index": 1, "state": {"build_id": "candidate34"},
                 "page_states": [{"build_id": "candidate34"}]},
            ]
            (batch / "batch-complete.json").write_text(json.dumps({
                "fixtures_captured": 2, "expected_build_id": "candidate34", "rows": rows,
            }))
            self.assertEqual(completed_batch(batch, 0, 2, "candidate34"), batch)
            self.assertIsNone(completed_batch(batch, 0, 2, "candidate35"))
            rows[1]["page_states"][0]["build_id"] = "candidate32"
            self.assertFalse(rows_match_build(rows, "candidate34"))

    def test_capture_command_forwards_an_optional_build_id_only_when_set(self):
        args = SimpleNamespace(device="device-id", frame_extractor=Path("extract"), expected_build_id="candidate34")
        command = capture_command(args, Path("output"), 4, 8)
        self.assertEqual(command[-2:], ["--expected-build-id", "candidate34"])
        args.expected_build_id = None
        self.assertNotIn("--expected-build-id", capture_command(args, Path("output"), 4, 8))


if __name__ == "__main__":
    unittest.main()
