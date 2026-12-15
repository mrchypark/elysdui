import unittest

import nested_risk_plan as nested


class NestedRiskPlanTest(unittest.TestCase):
    def setUp(self):
        self.contract = {
            "name": "test/Nested",
            "properties": {
                "config": {"type": "object", "required": ["name"], "properties": {
                    "name": {"type": "string", "required": True, "minLength": 2, "maxLength": 3},
                    "enabled": {"type": "boolean"},
                    "mode": {"type": "string", "enum": ["a", "b"], "nullable": True},
                    "note": {"type": "string"},
                }},
                "rows": {"type": "array", "minItems": 1, "maxItems": 2, "items": {"type": "object", "required": ["id"], "properties": {
                    "id": {"type": "integer", "required": True, "min": 1, "max": 2},
                    "visible": {"type": "boolean"},
                }}},
                "choice": {"oneOf": [
                    {"type": "object", "required": ["kind", "enabled"], "properties": {
                        "kind": {"type": "string", "enum": ["alpha"]},
                        "enabled": {"type": "boolean"},
                    }},
                    {"type": "object", "required": ["kind", "name"], "properties": {
                        "kind": {"type": "string", "enum": ["beta"]},
                        "name": {"type": "string"},
                    }},
                ]},
            },
        }
        self.fixtures = [{"name": "test/Nested", "props": {
            "config": {"name": "ok", "enabled": False, "mode": "a"},
            "rows": [{"id": 1, "visible": False}],
            "choice": {"kind": "alpha", "enabled": False},
        }}]

    def test_nested_leaves_preserve_required_container_fields(self):
        cases = list(nested.iter_cases({"contracts": [self.contract]}, self.fixtures))
        enabled = [case for case in cases if case["nestedBoundary"]["jsonPath"] == "$.props.config.enabled"]
        self.assertEqual({case["actualProps"]["config"].get("enabled", "absent") for case in enabled}, {"absent", False, True})
        self.assertTrue(all("name" in case["actualProps"]["config"] for case in enabled))
        self.assertTrue(all(case["sourceContractPaths"][0].endswith(".config.enabled") for case in enabled))
        note = [case["actualProps"]["config"].get("note", "absent") for case in cases if case["nestedBoundary"]["jsonPath"] == "$.props.config.note"]
        self.assertTrue({"absent", "", "a", "é", "😀", 0} <= set(note))

    def test_union_uses_schema_path_without_polluting_json_path(self):
        cases = list(nested.iter_cases({"contracts": [self.contract]}, self.fixtures))
        enabled = [case for case in cases if case["nestedBoundary"]["jsonPath"] == "$.props.choice.enabled"]
        self.assertEqual({case["actualProps"]["choice"].get("enabled", "absent") for case in enabled}, {"absent", False, True})
        self.assertTrue(all(case["actualProps"]["choice"].get("kind") == "alpha" for case in enabled))
        self.assertTrue(all("oneOf[0]" in case["sourceContractPaths"][0] for case in enabled))
        self.assertTrue(all("oneOf" not in case["nestedBoundary"]["jsonPath"] for case in enabled))

    def test_nullable_container_and_union_boundaries_use_the_real_json_path(self):
        contract = {
            "name": "test/NullableContainers",
            "properties": {
                "items": {"type": "array", "nullable": True, "items": {"type": "string"}},
                "config": {"type": "object", "nullable": True, "required": ["name"], "properties": {
                    "name": {"type": "string", "required": True},
                }},
                "choice": {"nullable": True, "oneOf": [
                    {"type": "object", "required": ["kind"], "properties": {"kind": {"type": "string", "enum": ["a"]}}},
                    {"type": "object", "required": ["kind"], "properties": {"kind": {"type": "string", "enum": ["b"]}}},
                ]},
            },
        }
        fixtures = [{"name": "test/NullableContainers", "props": {
            "items": ["item"], "config": {"name": "name"}, "choice": {"kind": "a"},
        }}]
        cases = list(nested.iter_cases({"contracts": [contract]}, fixtures))
        null_cases = [case for case in cases if case["nestedBoundary"]["selection"] == "nullable-null"]
        self.assertEqual({case["nestedBoundary"]["jsonPath"] for case in null_cases},
                         {"$.props.items", "$.props.config", "$.props.choice"})
        self.assertTrue(all(case["expectedOracleCategory"] == "layoutreview" for case in null_cases))
        self.assertTrue(all(case["actualProps"][case["changedKeys"][0]] is None for case in null_cases))
        choice = next(case for case in null_cases if case["nestedBoundary"]["jsonPath"] == "$.props.choice")
        self.assertNotIn("oneOf", choice["nestedBoundary"]["jsonPath"])
        self.assertTrue(choice["sourceContractPaths"][0].endswith(".choice"))

    def test_whole_contract_oracle_and_determinism(self):
        first = list(nested.iter_cases({"contracts": [self.contract]}, self.fixtures))
        second = list(nested.iter_cases({"contracts": [self.contract]}, self.fixtures))
        self.assertEqual(first, second)
        self.assertEqual(len(first), len({case["stableId"] for case in first}))
        rejects = [case for case in first if case["nestedBoundary"]["knownRejectNegativeControl"]]
        self.assertTrue(rejects)
        self.assertTrue(all(case["expectedOracleCategory"] == "reject" for case in rejects))
        selections = {case["nestedBoundary"]["selection"] for case in first}
        self.assertTrue({"nullable-null", "enum", "minLength-1", "minLength", "maxLength", "maxLength+1",
                         "min-1", "min", "max", "max+1", "minItems-1", "minItems", "maxItems", "maxItems+1"} <= selections)


if __name__ == "__main__":
    unittest.main()
