import unittest

from tools.motion_dynamics import (
    DoorMotionParameters,
    breakaway_user_torque_nm,
    eccentric_gravity_support_couple_n,
    required_user_torque_nm,
)


class MotionDynamicsTests(unittest.TestCase):
    def test_moving_torque_decomposition(self):
        params = DoorMotionParameters(2.0, 0.5, 1.0, 0.3, 0.2, 0.4, 0.1)
        self.assertAlmostEqual(required_user_torque_nm(params, 2.0, 1.0), 4.0)

    def test_reverse_motion_reverses_resistance(self):
        params = DoorMotionParameters(0.0, coulomb_friction_nm=1.0, pressure_torque_nm=0.25)
        self.assertAlmostEqual(required_user_torque_nm(params, -1.0, 0.0), -1.25)

    def test_breakaway_uses_declared_direction(self):
        params = DoorMotionParameters(1.0, coulomb_friction_nm=1.0, seal_resistance_nm=0.5, pressure_torque_nm=0.25)
        self.assertAlmostEqual(breakaway_user_torque_nm(params, 1), 1.25)
        self.assertAlmostEqual(breakaway_user_torque_nm(params, -1), -1.75)

    def test_eccentric_gravity_support_couple(self):
        value = eccentric_gravity_support_couple_n(80.0, 0.5, 0.035, 0.1, 0.035, 2.1)
        self.assertAlmostEqual(value, 149.43466666666666, places=10)

    def test_centre_of_gravity_on_pivot_axis_has_zero_couple(self):
        value = eccentric_gravity_support_couple_n(80.0, 0.5, 0.035, 0.5, 0.035, 2.1)
        self.assertEqual(value, 0.0)

    def test_zero_velocity_requires_explicit_breakaway_direction(self):
        params = DoorMotionParameters(1.0, coulomb_friction_nm=1.0)
        self.assertEqual(required_user_torque_nm(params, 0.0, 0.0), 0.0)
        with self.assertRaises(ValueError):
            breakaway_user_torque_nm(params, 0)

    def test_negative_damping_rejected(self):
        params = DoorMotionParameters(1.0, viscous_damping_nms=-0.1)
        with self.assertRaises(ValueError):
            params.validate()

    def test_nonfinite_motion_rejected(self):
        params = DoorMotionParameters(1.0)
        with self.assertRaises(ValueError):
            required_user_torque_nm(params, float("nan"), 0.0)


if __name__ == "__main__":
    unittest.main()
