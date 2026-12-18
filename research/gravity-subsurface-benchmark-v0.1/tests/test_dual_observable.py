import unittest
from sensors.dual_observable import (SHALLOW, DEEP_UNSCALED, gravity_down,
    vertical_gradient_eotvos, rescale_density_to_match_reference)


class DualObservableTests(unittest.TestCase):
    def test_density_scaling_matches_one_station_gravity(self):
        deep=rescale_density_to_match_reference(DEEP_UNSCALED,gravity_down(SHALLOW))
        self.assertAlmostEqual(gravity_down(SHALLOW),gravity_down(deep),places=12)

    def test_gradient_discriminates_reference_matched_models(self):
        deep=rescale_density_to_match_reference(DEEP_UNSCALED,gravity_down(SHALLOW))
        separation=abs(vertical_gradient_eotvos(SHALLOW,1.)-
                       vertical_gradient_eotvos(deep,1.))
        self.assertGreater(separation,50.)

    def test_finite_difference_baseline_converges(self):
        a=vertical_gradient_eotvos(SHALLOW,0.25)
        b=vertical_gradient_eotvos(SHALLOW,1.)
        c=vertical_gradient_eotvos(SHALLOW,5.)
        self.assertLess(abs(a-b),0.01)
        self.assertLess(abs(c-b),0.2)

    def test_invalid_baseline_fails_closed(self):
        with self.assertRaises(ValueError):
            vertical_gradient_eotvos(SHALLOW,0.)

    def test_off_axis_gravity_profile_also_discriminates(self):
        deep=rescale_density_to_match_reference(DEEP_UNSCALED,gravity_down(SHALLOW))
        offsets=(-500.,-300.,-150.,150.,300.,500.)
        differences=[abs(gravity_down(SHALLOW,easting_m=x)-gravity_down(deep,easting_m=x)) for x in offsets]
        self.assertGreater(max(differences),0.3)


if __name__=="__main__":
    unittest.main()
