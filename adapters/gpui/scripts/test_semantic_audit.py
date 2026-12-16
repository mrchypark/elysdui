import importlib.util
import unittest
from pathlib import Path


SCRIPT = Path(__file__).with_name("semantic_audit.py")
SPEC = importlib.util.spec_from_file_location("semantic_audit", SCRIPT)
semantic_audit = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(semantic_audit)


class SemanticAuditTest(unittest.TestCase):
    def test_requires_contract_renderer_and_test_evidence(self):
        contracts = {"forms/Input": {"properties": {"label": {}}, "events": ["change"]}}
        renderer = {"src/input.rs": 'match kind { "forms/Input" => prop("label") }'}
        tests = {"tests/input.rs": 'fixture("forms/Input", "label")'}

        results = semantic_audit.audit_rows(
            [
                {"component": "forms/Input", "property": "label"},
                {"component": "forms/Input", "event": "change"},
                {"component": "forms/Input", "property": "missing"},
            ],
            contracts,
            renderer,
            tests,
        )

        self.assertEqual(results[0]["status"], "literal_candidate")
        self.assertEqual(results[1]["status"], "unproven")
        self.assertEqual(results[1]["missing"], ["renderer", "test"])
        self.assertEqual(results[2]["missing"], ["contract"])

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
        self.assertEqual(semantic_audit.audit_rows(*args, passed={semantic_audit.CLICK})[0]["status"], "unproven")

    def test_audits_every_row_without_filtering(self):
        rows = [{"component": "missing", "property": "value"} for _ in range(9722)]
        results = semantic_audit.audit_rows(rows, {}, {}, {})

        self.assertEqual(len(results), 9722)
        self.assertEqual({result["status"] for result in results}, {"unproven"})
        self.assertEqual(results[-1]["row"], 9721)


if __name__ == "__main__":
    unittest.main()
