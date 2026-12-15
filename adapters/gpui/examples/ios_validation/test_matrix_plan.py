import unittest
from pathlib import Path

from capture_matrix import SIZE_POINTS
import matrix_plan


class MatrixPlanTest(unittest.TestCase):
    def test_cartesian_count_and_absent_boolean(self):
        contract = {"name": "test/Control", "properties": {"enabled": {"type": "boolean"}, "mode": {"type": "string", "enum": ["a", "b"]}}}
        result = matrix_plan.contract_plan(contract)
        self.assertEqual(result["finiteCombinations"], 9)
        self.assertEqual(result["environmentCombinations"], 192)
        self.assertEqual(result["fullCaseCount"], 1728)
        values = [case["properties"] for batch in matrix_plan.iter_case_batches(contract, 2) for case in batch]
        self.assertEqual(len(values), 1728)
        finite = {(repr(v["enabled"]), repr(v["mode"])) for v in values}
        self.assertEqual(len(finite), 9)
        self.assertEqual({enabled for enabled, _ in finite}, {repr(matrix_plan.ABSENT), "False", "True"})

    def test_recursive_descriptions_and_union_coverage(self):
        contract = {"name": "test/Nested", "properties": {"label": {"type": "string", "maxLength": 2}, "options": {"type": "array", "items": {"type": "object", "properties": {"visible": {"type": "boolean"}, "weight": {"type": "integer", "min": 1}}}}}}
        result = matrix_plan.contract_plan(contract)
        self.assertEqual(result["finiteAxes"], [])
        self.assertEqual(result["finiteCombinations"], 1)
        domains = result["propertyDomains"]
        self.assertEqual(set(domains), {"label", "options"})
        self.assertIn("unbounded", domains["label"])
        self.assertIn("unbounded", domains["options"])
        self.assertEqual(matrix_plan.product_size(list(matrix_plan.ENVIRONMENTS.items())), 192)

    def test_manifest_lower_bound(self):
        manifest = matrix_plan.load_manifest(Path(__file__).parents[3] / "gohtmx" / "catalogue_manifest.json.gz")
        result = matrix_plan.plan(manifest)
        self.assertEqual(result["contractCount"], len(manifest["contracts"]))
        source = {contract["name"]: contract for contract in manifest["contracts"]}
        self.assertEqual({contract["contract"] for contract in result["contracts"]}, set(source))
        for contract in result["contracts"]:
            self.assertEqual(set(contract["propertyDomains"]), set(source[contract["contract"]]["properties"]))
        self.assertGreater(result["finiteCombinationLowerBound"], result["contractCount"])
        self.assertEqual(result["captureStatus"], "captured_pending_visual_review")
        self.assertEqual(matrix_plan.SUPPORTED_CONTENT_SIZES, tuple(SIZE_POINTS))

    def test_stream_keeps_colliding_property_and_environment_names(self):
        contract = {"name": "test/Collision", "properties": {"appearance": {"type": "boolean"}}}
        case = next(matrix_plan.iter_case_batches(contract, 1))[0]
        self.assertIn("appearance", case["properties"])
        self.assertIn("appearance", case["environment"])
        self.assertEqual(case["properties"]["appearance"], matrix_plan.ABSENT)
        self.assertEqual(case["environment"]["appearance"], "light")


if __name__ == "__main__":
    unittest.main()
