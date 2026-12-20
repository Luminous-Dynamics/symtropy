import csv
import math
from pathlib import Path
import unittest

from reference import (
    EARTH_EQUATORIAL_RADIUS_M,
    EARTH_ROTATION_RAD_S,
    NodeInput,
    VelocityInput,
    PayloadItem,
    aggregate_payload_loads,
    equatorial_circular_traffic_reference,
    evaluate_node,
    relative_velocity_enu_m_s,
)


def make_node_input(altitude_m, geocentric_latitude_deg, payload_mass_kg, minimum_elevation_deg):
    return NodeInput(altitude_m, geocentric_latitude_deg, payload_mass_kg, minimum_elevation_deg,
                     1_798_000_000_000_000_000, "test-local-enu")


class NodeReferenceTests(unittest.TestCase):
    def test_frozen_fixtures(self):
        path = Path(__file__).parents[1] / "fixtures" / "node-cases.csv"
        with path.open(newline="", encoding="utf-8") as handle:
            for row in csv.DictReader(handle):
                with self.subTest(case=row["case_id"]):
                    n = evaluate_node(make_node_input(
                        float(row["altitude_km"]) * 1000,
                        float(row["latitude_deg"]),
                        float(row["payload_mass_kg"]),
                        float(row["minimum_elevation_deg"]),
                    ))
                    self.assertAlmostEqual(n.apparent_gravity_g, float(row["apparent_g"]), places=10)
                    self.assertAlmostEqual(math.hypot(*n.support_force_on_payload_enu_n), float(row["support_force_n"]), places=8)
                    self.assertAlmostEqual(n.earth_fixed_velocity_enu_m_s[0], float(row["platform_speed_m_s"]), places=8)
                    self.assertAlmostEqual(n.ground_arc_distance_m / 1000, float(row["ground_arc_km"]), places=6)
                    self.assertAlmostEqual(n.slant_range_m / 1000, float(row["slant_range_km"]), places=6)

    def test_equatorial_400_km_known_answer(self):
        n = evaluate_node(make_node_input(400_000, 0, 1, 10))
        self.assertAlmostEqual(n.apparent_gravity_g, 0.8810254569407312, places=12)

    def test_altitude_monotonicity(self):
        values = [evaluate_node(make_node_input(h * 1000, 0, 0, 10)).apparent_gravity_g for h in (300, 400, 500, 600)]
        self.assertTrue(all(values[i] > values[i + 1] for i in range(3)))

    def test_north_south_mirror(self):
        a = evaluate_node(make_node_input(400_000, 35, 1, 10))
        b = evaluate_node(make_node_input(400_000, -35, 1, 10))
        self.assertAlmostEqual(a.apparent_gravity_m_s2, b.apparent_gravity_m_s2, places=12)
        self.assertAlmostEqual(a.apparent_acceleration_enu_m_s2[1], -b.apparent_acceleration_enu_m_s2[1], places=12)

    def test_pole_has_zero_centrifugal_acceleration(self):
        n = evaluate_node(make_node_input(400_000, 90, 1, 10))
        self.assertAlmostEqual(math.hypot(*n.centrifugal_enu_m_s2), 0, places=12)
        self.assertAlmostEqual(n.apparent_gravity_m_s2, n.gravitational_acceleration_m_s2, places=12)

    def test_support_reaction_equal_and_opposite(self):
        n = evaluate_node(make_node_input(400_000, 20, 1, 10))
        for support, reaction in zip(n.support_force_on_payload_enu_n, n.payload_reaction_on_node_enu_n):
            self.assertAlmostEqual(support, -reaction, places=12)

    def test_aggregate_force_and_moment(self):
        n = evaluate_node(make_node_input(400_000, 0, 0, 10))
        items = (
            PayloadItem("east", 2, (3, 0, 0)),
            PayloadItem("centre", 1, (0, 0, 0)),
        )
        result = aggregate_payload_loads(items, n)
        self.assertEqual(result.payload_count, 2)
        self.assertAlmostEqual(result.total_mass_kg, 3)
        self.assertAlmostEqual(result.reaction_force_on_node_enu_n[2], -3 * n.apparent_gravity_m_s2)
        self.assertAlmostEqual(result.moment_about_node_origin_enu_nm[1], 6 * n.apparent_gravity_m_s2)

    def test_aggregate_input_order_invariance(self):
        n = evaluate_node(make_node_input(400_000, 23, 0, 10))
        a = PayloadItem("a", 1.25, (1, 2, 3))
        b = PayloadItem("b", 4.5, (-3, 0.5, 1))
        self.assertEqual(aggregate_payload_loads((a, b), n), aggregate_payload_loads((b, a), n))

    def test_invalid_payloads_fail_closed(self):
        n = evaluate_node(make_node_input(400_000, 0, 0, 10))
        invalid = [
            (PayloadItem("x", -1, (0, 0, 0)),),
            (PayloadItem("", 1, (0, 0, 0)),),
            (PayloadItem("x", 1, (math.inf, 0, 0)),),
            (PayloadItem("x", 1, (0, 0, 0)), PayloadItem("x", 2, (1, 0, 0))),
            (PayloadItem("large", float.fromhex("0x1.fffffffffffffp+1023"), (0, 0, 0)),),
        ]
        for items in invalid:
            with self.subTest(items=items):
                with self.assertRaises(ValueError):
                    aggregate_payload_loads(items, n)

    def test_relative_velocity_vector_subtraction(self):
        n = evaluate_node(make_node_input(400_000, 0, 0, 10))
        sample = VelocityInput(n.epoch_tai_ns, n.local_basis_id, (7000, 100, 20))
        v = relative_velocity_enu_m_s(sample, n)
        self.assertAlmostEqual(v[0], 7000 - EARTH_ROTATION_RAD_S * (EARTH_EQUATORIAL_RADIUS_M + 400_000), places=12)
        self.assertEqual(v[1:], (100.0, 20.0))

    def test_relative_velocity_invalid_fails_closed(self):
        n = evaluate_node(make_node_input(400_000, 0, 0, 10))
        for v in ((1, 2), (math.nan, 0, 0)):
            with self.subTest(v=v):
                with self.assertRaises(ValueError):
                    relative_velocity_enu_m_s(VelocityInput(n.epoch_tai_ns, n.local_basis_id, tuple(v)), n)

    def test_empty_node_basis_id_fails_closed(self):
        with self.assertRaisesRegex(ValueError, "local_basis_id"):
            evaluate_node(NodeInput(400_000, 0, 0, 10, 1_798_000_000_000_000_000, ""))

    def test_relative_velocity_rejects_epoch_and_basis_mismatch(self):
        node = evaluate_node(make_node_input(400_000, 0, 0, 10))
        with self.assertRaisesRegex(ValueError, "epoch mismatch"):
            relative_velocity_enu_m_s(VelocityInput(node.epoch_tai_ns + 1, node.local_basis_id, (1, 2, 3)), node)
        with self.assertRaisesRegex(ValueError, "basis mismatch"):
            relative_velocity_enu_m_s(VelocityInput(node.epoch_tai_ns, "wrong-enu", (1, 2, 3)), node)

    def test_horizon_monotonicity(self):
        lo = evaluate_node(make_node_input(400_000, 0, 0, 0))
        hi = evaluate_node(make_node_input(400_000, 0, 0, 20))
        self.assertGreater(lo.ground_arc_distance_m, hi.ground_arc_distance_m)
        self.assertGreater(lo.slant_range_m, hi.slant_range_m)

    def test_traffic_cases_are_ordered(self):
        values = equatorial_circular_traffic_reference(400_000)
        self.assertLess(values["coplanar_prograde"], values["polar_crossing"])
        self.assertLess(values["polar_crossing"], values["coplanar_retrograde"])

    def test_invalid_node_and_numeric_overflow_fail_closed(self):
        for x in (
            make_node_input(-1, 0, 1, 10),
            make_node_input(400_000, 91, 1, 10),
            make_node_input(400_000, 0, -1, 10),
            make_node_input(400_000, 0, 1, -0.1),
            make_node_input(math.nan, 0, 1, 10),
            make_node_input(1e308, 0, 1, 10),
        ):
            with self.subTest(x=x):
                with self.assertRaises(ValueError):
                    evaluate_node(x)


if __name__ == "__main__":
    unittest.main()
