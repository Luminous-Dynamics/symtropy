import unittest
from tools.system_model_3d import PointMass3D, point_payload_properties, gravity_overturning_moment_nm, yaw_acceleration_torque_nm


class SystemModel3DTests(unittest.TestCase):
    def test_payload_outside_leaf_footprint(self):
        p = point_payload_properties([PointMass3D(20.0,1.2,0.25,1.8)],0.1,0.035)
        self.assertAlmostEqual(p.yaw_inertia_kg_m2, 25.1245)
        self.assertAlmostEqual(p.cg_z_m, 1.8)

    def test_weighted_centre(self):
        p = point_payload_properties([PointMass3D(10,0,0,0),PointMass3D(30,2,0,2)],0,0)
        self.assertAlmostEqual(p.mass_kg,40)
        self.assertAlmostEqual(p.cg_x_m,1.5)
        self.assertAlmostEqual(p.cg_z_m,1.5)
        self.assertAlmostEqual(p.yaw_inertia_kg_m2,120)

    def test_gravity_moment(self):
        mx,my = gravity_overturning_moment_nm(100,0.4,0.1,0.1,0)
        self.assertAlmostEqual(mx,-98.0665)
        self.assertAlmostEqual(my,294.1995)

    def test_inertia_is_zero_at_constant_speed(self):
        self.assertEqual(yaw_acceleration_torque_nm(20,0),0)
        self.assertEqual(yaw_acceleration_torque_nm(20,2),40)

    def test_invalid_payloads(self):
        with self.assertRaises(ValueError):
            point_payload_properties([],0,0)
        with self.assertRaises(ValueError):
            point_payload_properties([PointMass3D(-1,0,0,0)],0,0)


if __name__ == "__main__":
    unittest.main()
