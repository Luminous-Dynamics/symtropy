import math
import numpy as np
from scipy.integrate import quad
from benchmarks import finite_window_link_bias_v06 as bench


def test_density_normalizations():
    assert math.isclose(bench.V2, math.pi / 12.0, rel_tol=0, abs_tol=1e-15)
    assert math.isclose(quad(bench.p_invariant_intensity, 0, np.inf)[0], 1.0, rel_tol=1e-10)
    assert math.isclose(quad(bench.p_finite_cone_limit, 0, np.inf)[0], 1.0, rel_tol=1e-10)
    assert math.isclose(quad(bench.p_product_window, 0, bench.S_C)[0], 1.0, rel_tol=1e-10)


def test_finite_cone_normalization():
    for that in (2.5, 3.0, 5.0, 8.0):
        assert math.isclose(quad(lambda s: bench.p_finite_cone(s, that), 0, that)[0], 1.0, rel_tol=1e-9)


def test_cone_law_approaches_its_distinct_limit():
    edges = np.linspace(0.0, 5.5, 23)
    p_limit = bench.integrate_bins(edges, bench.p_finite_cone_limit)
    tvs = [bench.tv_distance(bench.integrate_bins(edges, lambda s, T=T: bench.p_finite_cone(s, T)), p_limit)
           for T in (3.0, 5.0, 8.0, 12.0)]
    assert all(tvs[i+1] < tvs[i] for i in range(len(tvs)-1))


def test_numba_kernel_matches_python_oracle():
    t = np.array([1.0, 2.0, 1.5, 1.5], dtype=np.float64)
    x = np.array([0.0, 0.0, 1.4, -1.4], dtype=np.float64)
    y = np.zeros(4, dtype=np.float64)
    cands = np.arange(4, dtype=np.int64)
    got = bench.link_mask(t, x, y, cands)
    assert np.array_equal(got, bench._link_mask_python(t, x, y, cands))
    assert bool(got[0]) and not bool(got[1])


def test_product_window_contained_by_outer_cones():
    assert bench.S_C * math.cosh(bench.CHI_C) < 8.0 < 10.0


def test_persisted_receipt_matches_benchmark_and_outputs():
    import hashlib
    import json
    from pathlib import Path
    root = Path(__file__).resolve().parents[1]
    receipt = json.loads((root / "results" / "finite_window_link_bias_receipt.json").read_text())
    assert receipt["status"] == "executed_python_reference"
    assert receipt["benchmark_code_sha256"] == hashlib.sha256((root / "benchmarks" / "finite_window_link_bias_v06.py").read_bytes()).hexdigest()
    assert receipt["points_generated_total"] == 333149
    for name, digest in receipt["output_sha256"].items():
        assert hashlib.sha256((root / "results" / name).read_bytes()).hexdigest() == digest
