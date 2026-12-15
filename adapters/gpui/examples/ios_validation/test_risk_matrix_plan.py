import unittest

import risk_matrix_plan as risk


class RiskMatrixPlanTest(unittest.TestCase):
    def setUp(self):
        self.contract = {"name": "test/Control", "properties": {
            "disabled": {"type": "boolean"}, "readonly": {"type": "boolean"},
            "mode": {"type": "string", "enum": ["a", "b"]},
            "label": {"type": "string", "maxLength": 2}, "count": {"type": "integer", "min": 1, "max": 2},
            "items": {"type": "array", "items": {"type": "string"}},
            "config": {"type": "object", "required": ["name"], "properties": {"name": {"type": "string"}}},
        }}
        self.fixtures = [{"name": "test/Control", "props": {"disabled": False, "readonly": False, "mode": "a", "label": "ok", "count": 1, "items": ["x"], "config": {"name": "x"}}}]

    def test_finite_coverage_and_stable_ids(self):
        cases = list(risk.iter_cases({"contracts": [self.contract]}, self.fixtures))
        property_cases = [case for case in cases if case["kind"] == "property"]
        changed = {(case["changedKeys"][0], repr(case["actualProps"].get(case["changedKeys"][0], risk.ABSENT))) for case in property_cases}
        changed.update((name, repr(self.fixtures[0]["props"].get(name, risk.ABSENT))) for name in self.contract["properties"])
        self.assertTrue({("disabled", "False"), ("disabled", "True"), ("disabled", repr(risk.ABSENT))} <= changed)
        self.assertTrue({("mode", "'a'"), ("mode", "'b'"), ("mode", repr(risk.ABSENT))} <= changed)
        self.assertEqual(len(cases), len({case["stableId"] for case in cases}))
        self.assertEqual(cases, list(risk.iter_cases({"contracts": [self.contract]}, self.fixtures)))

    def test_one_property_changes_and_invalids_reject(self):
        baseline = self.fixtures[0]["props"]
        cases = list(risk.iter_cases({"contracts": [self.contract]}, self.fixtures))
        for case in cases:
            if case["kind"] != "property":
                continue
            key = case["changedKeys"][0]
            changed = {name for name in set(baseline) | set(case["actualProps"]) if baseline.get(name, risk.ABSENT) != case["actualProps"].get(name, risk.ABSENT)}
            self.assertEqual(changed, {key})
        rejects = [case for case in cases if case["expectedOracleCategory"] == "reject"]
        self.assertTrue(rejects)
        self.assertTrue(all(case["kind"] == "property" for case in rejects))

    def test_risk_tuples_and_environment_coverage(self):
        cases = list(risk.iter_cases({"contracts": [self.contract]}, self.fixtures))
        tuples = [case for case in cases if case["kind"] == "high-risk-tuple"]
        self.assertEqual(len(tuples), 3)
        self.assertTrue(all(set(case["changedKeys"]) <= {"disabled", "readonly"} for case in tuples))
        environments = [case["environment"] for case in cases if case["kind"] == "environment"]
        self.assertEqual({item["font"] for item in environments if item["width"] == "default" and item["appearance"] == "light" and not item["reduceMotion"]}, set(risk.SIZE_POINTS))
        self.assertTrue(any(item["width"] == "narrow" and item["appearance"] == "dark" and item["reduceMotion"] for item in environments))
        summary = risk.inventory({"contracts": [self.contract]}, self.fixtures)
        self.assertEqual(summary["caseCount"], len(cases))

    def test_identifier_and_nested_boundaries_use_contract_constraints(self):
        action = {"type": "string", "format": "action"}
        for value in ("", "é", "😀", "x" * 129):
            self.assertEqual(risk.oracle_for(action, value), "reject")
        self.assertEqual(risk.oracle_for(action, "save-profile"), "layoutreview")
        nested = {"type": "array", "items": {"type": "object", "properties": {"id": {**action, "required": True}}}}
        self.assertEqual(risk.oracle_for(nested, [{"id": ""}]), "reject")
        self.assertEqual(risk.oracle_for(nested, [{}]), "reject")
        self.assertEqual(risk.oracle_for(nested, [{"id": "save"}]), "layoutreview")
        self.assertEqual(risk.required_object(nested["items"]), {"id": "x"})
        union = {"oneOf": [{"type": "integer"}, {"type": "string"}]}
        self.assertIn(0, risk.boundary_values(union, None))
        self.assertIn("", risk.boundary_values(union, None))
        self.assertEqual(risk.oracle_for(union, []), "reject")


if __name__ == "__main__":
    unittest.main()
