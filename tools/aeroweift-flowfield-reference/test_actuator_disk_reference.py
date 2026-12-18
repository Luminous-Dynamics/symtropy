import unittest

from actuator_disk_reference import ReferenceInputError, ideal_hover_actuator_disk


class IdealHoverActuatorDiskTests(unittest.TestCase):
    def test_momentum_thrust_closes(self):
        result = ideal_hover_actuator_disk(500.0, 1.225, 1.0)
        self.assertAlmostEqual(result["momentum_recovered_thrust_n"], 500.0, places=10)
        self.assertLess(result["momentum_balance_relative_error"], 1e-12)

    def test_ideal_power_closes_to_far_wake_kinetic_flux(self):
        result = ideal_hover_actuator_disk(500.0, 1.225, 1.0)
        self.assertAlmostEqual(result["far_wake_kinetic_power_w"], result["ideal_induced_power_w"], places=10)
        self.assertLess(result["power_balance_relative_error"], 1e-12)

    def test_far_wake_velocity_is_twice_disk_induced_velocity(self):
        result = ideal_hover_actuator_disk(500.0, 1.225, 1.0)
        self.assertAlmostEqual(result["far_wake_velocity_m_s"], 2.0 * result["induced_velocity_at_disk_m_s"])

    def test_ideal_far_wake_area_is_half_disk_area(self):
        result = ideal_hover_actuator_disk(500.0, 1.225, 1.0)
        self.assertAlmostEqual(result["far_wake_to_disk_area_ratio"], 0.5)

    def test_mass_flow_matches_disk_continuity(self):
        result = ideal_hover_actuator_disk(500.0, 1.225, 1.0)
        expected = 1.225 * result["disk_area_m2"] * result["induced_velocity_at_disk_m_s"]
        self.assertAlmostEqual(result["mass_flow_kg_s"], expected)

    def test_thrust_scaling_is_square_root_in_induced_velocity(self):
        a = ideal_hover_actuator_disk(500.0, 1.225, 1.0)
        b = ideal_hover_actuator_disk(2000.0, 1.225, 1.0)
        self.assertAlmostEqual(b["induced_velocity_at_disk_m_s"] / a["induced_velocity_at_disk_m_s"], 2.0)

    def test_density_scaling_is_inverse_square_root(self):
        a = ideal_hover_actuator_disk(500.0, 1.0, 1.0)
        b = ideal_hover_actuator_disk(500.0, 4.0, 1.0)
        self.assertAlmostEqual(b["induced_velocity_at_disk_m_s"] / a["induced_velocity_at_disk_m_s"], 0.5)

    def test_radius_scaling_is_inverse_radius(self):
        a = ideal_hover_actuator_disk(500.0, 1.225, 1.0)
        b = ideal_hover_actuator_disk(500.0, 1.225, 2.0)
        self.assertAlmostEqual(b["induced_velocity_at_disk_m_s"] / a["induced_velocity_at_disk_m_s"], 0.5)

    def test_rejects_zero_negative_nonfinite_and_bool_inputs(self):
        bad_values = [0.0, -1.0, float("nan"), float("inf"), True]
        for bad in bad_values:
            with self.subTest(bad=bad):
                with self.assertRaises(ReferenceInputError):
                    ideal_hover_actuator_disk(bad, 1.225, 1.0)

    def test_reference_states_its_own_claim_ceiling(self):
        result = ideal_hover_actuator_disk(500.0, 1.225, 1.0)
        self.assertEqual(result["model"], "ideal_isolated_hover_actuator_disk_1d")


if __name__ == "__main__":
    unittest.main()
