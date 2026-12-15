import gzip
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from types import SimpleNamespace

from capture_matrix import (case_configuration, indices, page_offsets, review_outcome,
                            risk_cases, settled, preferences_applied, validate_state_configuration,
                            transition_stable, verify_marker_records, verify_build_identity,
                            extract_recording)


class CaptureProtocolTests(unittest.TestCase):
    def test_native_build_identity_rejects_old_or_missing_builds(self):
        verify_build_identity({"build_id": "candidate34"}, "candidate34")
        with self.assertRaises(RuntimeError):
            verify_build_identity({"build_id": "candidate32"}, "candidate34")
        with self.assertRaises(RuntimeError):
            verify_build_identity({}, "candidate34")

    def test_video_extraction_rejects_frames_from_another_native_build(self):
        with TemporaryDirectory() as directory:
            with self.assertRaises(RuntimeError):
                extract_recording(Path(directory), [{"page_states": [{"build_id": "candidate32"}]}],
                                  Path(directory) / "unused-extractor", "candidate34")

    def test_correct_timestamp_cannot_pass_a_wrong_pixel_marker(self):
        pages = [{"name": "frame.png", "state": {"capture_marker": "0123456789abcdef"}}]
        verify_marker_records(pages, [{"name": "frame.png", "capture_marker": "0123456789abcdef"}])
        with self.assertRaises(RuntimeError):
            verify_marker_records(pages, [{"name": "frame.png", "capture_marker": "0123456789abcdee"}])
        with self.assertRaises(RuntimeError):
            verify_marker_records(pages, [])

    def test_ready_requires_matching_command_fixture_and_real_orientation(self):
        state = {"mode": "catalogue-review", "review_sequence": 15,
                 "review_ready": True, "fixture_index": 4,
                 "viewport": {"width": 402, "height": 874}}
        self.assertTrue(settled(state, 15, 4, "portrait"))
        self.assertFalse(settled(state, 14, 4, "portrait"))
        self.assertFalse(settled(state, 15, 3, "portrait"))
        self.assertFalse(settled(state, 15, 4, "landscape"))
        state["review_ready"] = False
        self.assertFalse(settled(state, 15, 4, "portrait"))
        state["review_ready"] = True
        state["media_pending"] = 1
        self.assertFalse(settled(state, 15, 4, "portrait"))
        state["media_pending"] = 0
        self.assertTrue(settled(state, 15, 4, "portrait"))

    def test_capture_waits_for_delayed_theme_and_font_preferences(self):
        configuration = {"size": "large", "appearance": "dark", "width_class": "default",
                         "expected_reduced_motion": "off"}
        state = {"font_scale": 1, "theme": "light", "system_reduce_motion": False,
                 "reduced_motion": False}
        self.assertFalse(preferences_applied(state, configuration))
        state["theme"] = "dark"
        self.assertTrue(preferences_applied(state, configuration))
        state["font_scale"] = 53 / 17
        self.assertFalse(preferences_applied(state, configuration))
        state["font_scale"] = 1
        state["system_reduce_motion"] = True
        self.assertFalse(preferences_applied(state, configuration))

    def test_transition_requires_two_matching_preference_correct_states(self):
        configuration = {"size": "large", "appearance": "dark", "width_class": "default",
                         "expected_reduced_motion": "off"}
        state = {"mode": "catalogue-review", "review_sequence": 15,
                 "review_ready": True, "fixture_index": 4,
                 "media_pending": 0, "theme": "dark", "font_scale": 1,
                 "system_reduce_motion": False, "reduced_motion": False,
                 "capture_marker": "marker-1", "viewport": {"width": 820, "height": 1180}}
        self.assertTrue(transition_stable(state, dict(state), configuration, 15, 4, "portrait"))
        self.assertFalse(transition_stable(state, {**state, "theme": "light"}, configuration, 15, 4, "portrait"))
        self.assertFalse(transition_stable(state, {**state, "viewport": {"width": 820, "height": 1000}}, configuration, 15, 4, "portrait"))

    def test_app_requested_orientation_requires_accepted_native_geometry(self):
        configuration = {"size": "large", "appearance": "light", "orientation": "landscape",
                         "orientation_mode": "app-requested", "expected_reduced_motion": "off"}
        state = {"font_scale": 1, "theme": "light", "system_reduce_motion": False,
                 "reduced_motion": False, "viewport": {"width": 1180, "height": 820}}
        self.assertFalse(preferences_applied(state, configuration))
        geometry = {"requested_orientation": "landscape", "request_error": None,
                    "root_width": 1180, "root_height": 820}
        self.assertTrue(preferences_applied({**state, "ios_geometry": geometry}, configuration))
        self.assertFalse(preferences_applied({**state, "ios_geometry": {**geometry, "root_width": 820}}, configuration))
        self.assertFalse(preferences_applied({**state, "ios_geometry": {**geometry, "request_error": {"code": 101}}}, configuration))

    def test_pages_cover_tall_content_with_overlap_and_reach_exact_bottom(self):
        self.assertEqual(page_offsets(0, 500), [0])
        self.assertEqual(page_offsets(950, 500), [0, 400, 800, 950])
        with self.assertRaises(ValueError):
            page_offsets(1, 0)

    def test_index_ranges_are_bounded_and_unique(self):
        self.assertEqual(indices("0:3,2,5", 6), [0, 1, 2, 5])
        self.assertEqual(indices(":", 3), [0, 1, 2])
        with self.assertRaises(ValueError):
            indices("6", 6)

    def test_gzip_risk_cases_select_offset_limit_and_validate_fixture_contract(self):
        fixtures = [{"name": "buttons/Primary"}, {"name": "forms/Text"}]
        cases = [
            {"stableId": "risk-01", "contract": "buttons/Primary", "baselineFixtureIndex": 0,
             "actualProps": {"label": "Save"}, "expectedOracleCategory": "layoutreview",
             "environment": {"font": "large", "width": "default", "appearance": "light", "reduceMotion": False}},
            {"stableId": "risk-02", "contract": "forms/Text", "baselineFixtureIndex": 1,
             "actualProps": {"maxLength": "wrong"}, "expectedOracleCategory": "reject",
             "environment": {"font": "large", "width": "default", "appearance": "light", "reduceMotion": False}},
        ]
        with TemporaryDirectory() as directory:
            path = Path(directory) / "accepted-risk-cases-v2.jsonl.gz"
            with gzip.open(path, "wt", encoding="utf-8") as output:
                for case in cases:
                    output.write(json.dumps(case) + "\n")
            selected = list(risk_cases(path, 1, 1, fixtures))
        self.assertEqual(selected, [cases[1]])

    def test_risk_rejection_requires_host_error_and_environment_is_realizable(self):
        self.assertTrue(review_outcome({"review_error": "invalid identifier"}, True))
        self.assertFalse(review_outcome({"review_error": None}, True))
        self.assertTrue(review_outcome({"review_error": None}, False))
        with self.assertRaises(RuntimeError):
            review_outcome({"review_error": "stale rejection"}, False)
        args = SimpleNamespace(size="large", appearance="light", orientation="portrait", width_class="narrow")
        environment = {"font": "accessibility-large", "width": "default", "appearance": "dark", "reduceMotion": True}
        self.assertEqual(case_configuration(args, environment), {
            "size": "accessibility-large", "appearance": "dark", "orientation": "portrait",
            "expected_reduced_motion": "on",
            "width_class": "default",
        })
        with self.assertRaises(RuntimeError):
            case_configuration(args, {**environment, "width": "wide"})

    def test_width_class_rejects_wrong_actual_viewport(self):
        base = {"font_scale": 1, "theme": "light", "system_reduce_motion": False,
                "reduced_motion": False}
        narrow = {"size": "large", "appearance": "light", "expected_reduced_motion": "off",
                  "width_class": "narrow"}
        wide = {**narrow, "width_class": "wide"}
        validate_state_configuration({**base, "viewport": {"width": 559}}, narrow)
        validate_state_configuration({**base, "viewport": {"width": 560}}, wide)
        with self.assertRaises(RuntimeError):
            validate_state_configuration({**base, "viewport": {"width": 560}}, narrow)
        with self.assertRaises(RuntimeError):
            validate_state_configuration({**base, "viewport": {"width": 559}}, wide)


if __name__ == "__main__":
    unittest.main()
