import unittest

from tools.motion_reference import (
    PointMass,
    equivalent_handle_force_n,
    payload_inertia_kg_m2,
    rectangular_leaf_inertia_kg_m2,
    uniform_pressure_torque_nm,
)


class MotionReferenceTests(unittest.TestCase):
    def test_reference_leaf_inertia_includes_thickness(self):
        value = rectangular_leaf_inertia_kg_m2(80.0, 1.0, 0.07, 0.1)
        self.assertAlmostEqual(value, 19.499333333333336, places=10)

    def test_centre_pivot_reduces_leaf_inertia(self):
        edge = rectangular_leaf_inertia_kg_m2(80.0, 1.0, 0.07, 0.1)
        centre = rectangular_leaf_inertia_kg_m2(80.0, 1.0, 0.07, 0.5)
        self.assertLess(centre, edge)
        self.assertAlmostEqual(centre, 6.699333333333333, places=10)

    def test_point_payload_adds_parallel_axis_inertia(self):
        payload = PointMass(20.0, 0.9, 0.035)
        value = payload_inertia_kg_m2([payload], 0.1, 0.035, 1.0, 0.07)
        self.assertAlmostEqual(value, 12.8, places=10)

    def test_uniform_pressure_reference_case(self):
        torque = uniform_pressure_torque_nm(50.0, 1.0, 2.3, 0.1)
        self.assertAlmostEqual(torque, 46.0, places=10)
        self.assertAlmostEqual(
            equivalent_handle_force_n(torque, 0.9), 46.0 / 0.9, places=10
        )

    def test_centre_pivot_zeroes_uniform_pressure_yaw_torque(self):
        torque = uniform_pressure_torque_nm(50.0, 1.0, 2.3, 0.5)
        self.assertAlmostEqual(torque, 0.0, places=10)

    def test_invalid_pivot_is_rejected(self):
        with self.assertRaises(ValueError):
            rectangular_leaf_inertia_kg_m2(80.0, 1.0, 0.07, 1.1)

    def test_invalid_payload_location_is_rejected(self):
        with self.assertRaises(ValueError):
            payload_inertia_kg_m2(
                [PointMass(10.0, 1.2, 0.02)], 0.1, 0.035, 1.0, 0.07
            )


if __name__ == "__main__":
    unittest.main()
