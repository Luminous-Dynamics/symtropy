import math
import numpy as np
from scipy.integrate import quad
from benchmarks import finite_window_link_bias_v06 as bench


def test_analytic_profiles_normalize():
    assert math.isclose(bench.V2, math.pi / 12.0, rel_tol=0, abs_tol=1e-15)
    assert math.isclose(quad(bench.p_invariant_intensity, 0, np.inf)[0], 1.0, rel_tol=1e-10)
    assert math.isclose(quad(bench.p_finite_cone_limit, 0, np.inf)[0], 1.0, rel_tol=1e-10)
    assert math.isclose(quad(bench.p_product_window, 0, bench.S_C)[0], 1.0, rel_tol=1e-10)


def test_finite_cone_density_normalizes():
    for that in (2.5, 3.0, 5.0, 8.0):
        assert math.isclose(quad(lambda s: bench.p_finite_cone(s, that), 0, that)[0], 1.0, rel_tol=1e-9)


def test_constant_time_cone_approaches_its_distinct_limit():
    edges = np.linspace(0.0, 5.5, 23)
    limit = bench.integrate_bins(edges, bench.p_finite_cone_limit)
    tvs = [bench.tv_distance(bench.integrate_bins(edges, lambda s, T=T: bench.p_finite_cone(s, T)), limit)
           for T in (3.0, 5.0, 8.0, 12.0)]
    assert all(tvs[i + 1] < tvs[i] for i in range(len(tvs) - 1))


def test_accelerated_link_kernel_matches_python_oracle():
    t = np.array([1.0, 2.0, 1.5, 1.5], dtype=np.float64)
    x = np.array([0.0, 0.0, 1.4, -1.4], dtype=np.float64)
    y = np.zeros(4, dtype=np.float64)
    candidates = np.arange(4, dtype=np.int64)
    got = bench.link_mask(t, x, y, candidates)
    assert np.array_equal(got, bench._link_mask_python(t, x, y, candidates))
    assert bool(got[0]) and not bool(got[1])


def test_product_window_is_inside_eligible_outer_cones():
    assert bench.S_C * math.cosh(bench.CHI_C) < 8.0 < 10.0
