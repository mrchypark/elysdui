import importlib.util
import unittest
from pathlib import Path


SCRIPT = Path(__file__).with_name("semantic_audit.py")
SPEC = importlib.util.spec_from_file_location("semantic_audit", SCRIPT)
semantic_audit = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(semantic_audit)


class SemanticAuditTest(unittest.TestCase):
    def test_direct_mapping_is_static_even_with_a_passing_scoped_test(self):
        row = {"path": "crate::Input", "contract": "forms/Input", "method": "label",
               "kind": "method", "candidates": ["label"], "status": "direct"}
        contracts = {"forms/Input": {"properties": {"label": {}}}}
        renderer = {"src/input.rs": 'render("forms/Input")'}
        tests = {"tests/input.rs": 'fn input_label_changes() { let kind = "forms/Input"; }'}
        review = {"crate::Input": {"status": "direct", "contracts": ["forms/Input"],
                                   "files": ["src/input.rs"]}}
        result = semantic_audit.audit_rows([row], contracts, renderer, tests, review,
                                           {"input_label_changes"})[0]
        self.assertEqual(result["status"], "source_backed_static_match")
        self.assertEqual(result["evidence"]["renderer"], ["src/input.rs"])
        self.assertEqual(result["evidence"]["passed_test_scope"], ["input_label_changes"])
        self.assertNotIn("behavior_test_passed", result["status"])

    def test_classifies_non_direct_rows_without_promoting_candidates(self):
        rows = [
            {"status": "alternative", "method": "label"},
            {"status": "part", "method": "label"},
            {"status": "embedded", "method": "label"},
            {"status": "name_candidate", "method": "new"},
            {"status": "name_candidate", "contract": "forms/Input", "method": "missing",
             "kind": "method", "candidates": []},
        ]
        results = semantic_audit.audit_rows(rows, {"forms/Input": {"properties": {}}}, {}, {}, {})
        self.assertEqual([row["status"] for row in results],
                         ["alternative", "host_or_part", "embedded", "constructor", "outside_contract_surface"])
        self.assertEqual(results[-1]["missing"], [])
        self.assertEqual(results[-1]["evidence"]["declared_field_count"], 0)

    def test_real_callback_requires_explicit_mapping_and_a_passing_test(self):
        case = {"path": "ely_gpui_component::navigation::bottom_bar::BottomNavBar", "contract": "navigation/BottomNavBar", "method": "on_select",
                "kind": "callback", "candidates": []}
        contracts = {case["contract"]: {"events": ["change"]}}
        tests = {"click.rs": f"fn {semantic_audit.CLICK}() {{}}"}
        args = ([case], contracts, {}, tests)
        self.assertEqual(semantic_audit.audit_rows(*args)[0]["status"], "unproven")
        result = semantic_audit.audit_rows(*args, passed={semantic_audit.CLICK})[0]
        self.assertEqual(result["field"], "change")
        self.assertEqual(result["status"], "behavior_test_passed")
        case["path"] = "other::BottomNavBar"
        self.assertEqual(semantic_audit.audit_rows(*args, passed={semantic_audit.CLICK})[0]["status"],
                         "outside_contract_surface")

    def test_canonical_contract_route_and_alias_test_scope_are_detected(self):
        row = {"path": "crate::Thing", "contract": "account/OAuthButtons", "method": "label",
               "kind": "method", "candidates": ["label"], "status": "name_candidate"}
        contracts = {"account/OAuthButtons": {
            "chapter": "account", "primary": "LoginForm",
            "properties": {"label": {}}, "events": [],
        }}
        renderer = {"src/accounts.rs": 'match kind { "account/LoginForm" => render("label"); _ => {} }'}
        tests = {"tests/login.rs": 'fn login_label_aligns() { let kind = "account/LoginForm"; }'}
        result = semantic_audit.audit_rows(
            [row], contracts, renderer, tests, {}, {"login_label_aligns"})[0]
        self.assertEqual(result["status"], "source_backed_static_match")
        self.assertEqual(result["evidence"]["renderer"], ["src/accounts.rs"])
        self.assertEqual(result["evidence"]["renderer_detection"], "canonical_contract_literal")
        self.assertTrue(result["evidence"]["renderer_token_match"])
        self.assertIn("login_label_aligns", result["evidence"]["passed_test_scope"])

    def test_audits_every_row_without_filtering(self):
        rows = [{"component": "missing", "property": "value"} for _ in range(9722)]
        results = semantic_audit.audit_rows(rows, {}, {}, {}, {})
        self.assertEqual(len(results), 9722)
        self.assertEqual({result["status"] for result in results}, {"unproven"})
        self.assertEqual(results[-1]["row"], 9721)

    def test_property_matrix_evidence_promotes_only_bound_fields(self):
        row = {"path": "crate::Input", "contract": "forms/Input", "method": "label",
               "kind": "method", "candidates": ["label"], "status": "name_candidate"}
        contracts = {"forms/Input": {"properties": {"label": {}}, "events": []}}
        renderer = {"src/input.rs": 'match kind { "forms/Input" => render("label") }'}
        evidence = {("forms/Input", "label"): {"cases": 2, "accepted": 1, "rejected": 1,
                                               "unexpected": 0, "passed": True}}
        result = semantic_audit.audit_rows(
            [row], contracts, renderer, {}, {}, property_evidence=evidence)[0]
        self.assertEqual(result["status"], "property_matrix_passed")
        self.assertEqual(result["evidence"]["property_matrix_cases"], 2)
        evidence[("forms/Input", "label")]["unexpected"] = 1
        evidence[("forms/Input", "label")]["passed"] = False
        self.assertEqual(semantic_audit.audit_rows(
            [row], contracts, renderer, {}, {}, property_evidence=evidence)[0]["status"],
            "source_backed_static_match")

    def test_event_observation_promotes_only_matching_runtime_events(self):
        row = {"path": "crate::Button", "contract": "forms/Button", "method": "on_click",
               "kind": "callback", "candidates": ["click"], "status": "name_candidate"}
        contracts = {"forms/Button": {"properties": {}, "events": ["click"]}}
        renderer = {"src/button.rs": 'match kind { "forms/Button" => on_click() }'}
        evidence = {"forms/Button": {"event_names": {"click"},
                                     "samples": [{"event": "click", "value": "go"}]}}
        result = semantic_audit.audit_rows(
            [row], contracts, renderer, {}, {}, event_evidence=evidence)[0]
        self.assertEqual(result["status"], "event_interaction_observed")
        self.assertTrue(result["evidence"]["runtime_event_observation"])
        wrong = {"forms/Button": {"event_names": {"hover"}, "samples": []}}
        self.assertEqual(semantic_audit.audit_rows(
            [row], contracts, renderer, {}, {}, event_evidence=wrong)[0]["status"],
            "source_backed_static_match")

    def test_change_and_ely_change_observation_are_equivalent(self):
        row = {"path": "crate::Input", "contract": "forms/Input", "method": "on_change",
               "kind": "callback", "candidates": ["change"], "status": "name_candidate"}
        contracts = {"forms/Input": {"properties": {}, "events": ["change", "ely:change"]}}
        renderer = {"src/input.rs": 'match kind { "forms/Input" => on_change() }'}
        evidence = {"forms/Input": {"event_names": {"ely:change"},
                                    "samples": [{"event": "ely:change", "value": "x"}]}}
        result = semantic_audit.audit_rows(
            [row], contracts, renderer, {}, {}, event_evidence=evidence)[0]
        self.assertEqual(result["status"], "event_interaction_observed")
        self.assertEqual(result["evidence"]["equivalent_event"], "ely:change")

    def test_variant_not_applicable_rows_keep_their_explanation(self):
        row = {"path": "ely_gpui_component::forms::avatar::AvatarUpload",
               "contract": "data/AvatarUpload", "method": "on_change",
               "kind": "callback", "candidates": ["change"], "status": "name_candidate"}
        contracts = {"data/AvatarUpload": {"properties": {}, "events": ["change"]}}
        result = semantic_audit.audit_rows([row], contracts, {}, {})[0]
        self.assertEqual(result["status"], "not_applicable_variant")
        self.assertIn("Avatar display alias", result["evidence"]["variant"])

    def test_upstream_candidate_with_ely_fork_renderer_is_not_promoted(self):
        row = {"path": "gpui_component::checkbox::Checkbox", "contract": "forms/Checkbox",
               "method": "on_click", "kind": "callback", "candidates": ["click"],
               "status": "name_candidate"}
        contracts = {"forms/Checkbox": {"properties": {}, "events": ["click"]}}
        renderer = {"src/choices.rs": 'use ely_gpui_component::forms::Checkbox; match kind { "forms/Checkbox" => on_change() }'}
        evidence = {"forms/Checkbox": {"event_names": {"click"}, "samples": []}}
        result = semantic_audit.audit_rows(
            [row], contracts, renderer, {}, {}, event_evidence=evidence)[0]
        self.assertEqual(result["status"], "unused_upstream_candidate")
        self.assertEqual(result["evidence"]["renderer_detection"], "ely_fork_renderer_for_upstream_candidate")

    def test_ios_log_requires_actual_pass_and_successful_exit(self):
        log = "Test Case '-[SDUIValidationUITests testNativeCanvas]' passed (12 seconds)."
        with self.assertRaises(ValueError):
            semantic_audit.ios_passes(log)
        success = log + "\n** TEST EXECUTE SUCCEEDED **"
        self.assertEqual(semantic_audit.ios_passes(success), {"testNativeCanvas"})
        self.assertFalse(semantic_audit.ios_passes(success.replace("passed", "skipped")))

    def test_parses_successful_combined_test_log(self):
        self.assertEqual(semantic_audit.passed_tests(
            'test crate::behavior_case ... ok\ntest result: ok. 1 passed; 0 failed;\n'),
            {"behavior_case"})
        with self.assertRaises(ValueError):
            semantic_audit.passed_tests("test result: FAILED. 0 passed; 1 failed;")


if __name__ == "__main__":
    unittest.main()
