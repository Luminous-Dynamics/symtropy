import math
import numpy as np
from scipy.integrate import quad
from benchmarks import finite_window_link_bias_3plus1_pilot_v06 as bench


def test_3plus1_analytic_profiles_normalize():
    assert math.isclose(quad(bench.p_invariant, 0, np.inf)[0], 1.0, rel_tol=1e-9)
    assert math.isclose(quad(bench.p_cone_limit, 0, np.inf)[0], 1.0, rel_tol=1e-9)
    assert math.isclose(quad(bench.p_product, 0, bench.SC)[0], 1.0, rel_tol=1e-9)


def test_3plus1_finite_cone_density_normalizes():
    for T in (3.0, 4.0, 5.0):
        z = bench.norm_finite_cone(T)
        value = quad(lambda s: bench.p_finite_cone(s, T, z), 1e-9, T, epsabs=1e-8, limit=200)[0]
        assert math.isclose(value, 1.0, rel_tol=1e-8)


def test_3plus1_accelerated_kernel_matches_python_oracle():
    t = np.array([0.5, 1.0, 1.5, 2.0], dtype=float)
    xyz = np.array([[0., 0., 0.], [0., 0., 0.], [1.4, 0., 0.], [0., 0., 0.]])
    candidates = np.arange(len(t), dtype=np.int64)
    expected = bench.link_mask_python(t, xyz, candidates)
    assert np.array_equal(bench.link_mask_numba(t, xyz, candidates), expected)
    assert bool(expected[0]) and not bool(expected[-1])


def test_3plus1_product_window_fits_largest_outer_cone():
    assert bench.THATS[-1] > bench.SC * math.cosh(bench.CHI_C)
