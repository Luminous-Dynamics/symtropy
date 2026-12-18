"""Optional external parity tests against pinned Harmonica/Choclo prism gravity.

CI installs harmonica==0.7.0 before running the suite. Local environments
without the optional package skip this external comparator rather than report
an unverified pass.
"""
import importlib.util
import random
import unittest

import numpy as np
from test_prism_parity import prism_exact

HAS_HARMONICA = importlib.util.find_spec("harmonica") is not None


@unittest.skipUnless(HAS_HARMONICA, "Harmonica 0.7.0 not installed; external parity not run")
class HarmonicaParityTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import harmonica as hm
        import importlib.metadata
        cls.hm = hm
        cls.assert_version = importlib.metadata.version("harmonica")
        if cls.assert_version != "0.7.0":
            raise AssertionError(f"expected Harmonica 0.7.0, got {cls.assert_version}")

    def compare_case(self, prism, point, tolerance=1.0e-6):
        west, east, south, north, bottom, top, density = prism
        e, n, up = point
        coords = (np.asarray([e], dtype="float64"),
                  np.asarray([n], dtype="float64"),
                  np.asarray([up], dtype="float64"))
        prism_bounds = [west, east, south, north, bottom, top]
        ge = float(self.hm.prism_gravity(coords, prism_bounds, density, field="g_e")[0])
        gn = float(self.hm.prism_gravity(coords, prism_bounds, density, field="g_n")[0])
        gz_down = float(self.hm.prism_gravity(coords, prism_bounds, density, field="g_z")[0])
        expected = prism_exact(prism, point)
        actual = (ge, gn, gz_down)
        for component, a, b in zip(("g_e", "g_n", "g_z"), actual, expected):
            self.assertLessEqual(abs(a-b), tolerance, f"{component}: Harmonica={a}, local={b}, case={point}")

    def test_canonical_points(self):
        prism = (-100., 100., -150., 150., -1000., -100., 2670.)
        for point in [(0., 0., 0.), (50., 40., 0.), (350., -200., 30.), (-50., -20., 100.)]:
            with self.subTest(point=point):
                self.compare_case(prism, point)

    def test_randomized_prisms(self):
        rng = random.Random(812812)
        for i in range(20):
            west, south = rng.uniform(-300., -80.), rng.uniform(-250., -90.)
            east, north = west+rng.uniform(100., 400.), south+rng.uniform(100., 360.)
            top = -rng.uniform(50., 220.)
            bottom = top-rng.uniform(300., 1600.)
            density = rng.uniform(250., 3300.)
            prism = (west, east, south, north, bottom, top, density)
            point = (rng.uniform(-850., 850.), rng.uniform(-850., 850.), rng.uniform(0., 350.))
            with self.subTest(case=i):
                self.compare_case(prism, point)


if __name__ == "__main__":
    unittest.main()
