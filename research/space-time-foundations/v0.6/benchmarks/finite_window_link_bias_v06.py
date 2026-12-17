#!/usr/bin/env python3
"""SSRB v0.6: exact finite-cone vs product-window link-profile benchmark.

A root event at the origin is conditioned into a Poisson sprinkling of the
future cone R_T = J+(0) intersect {t<T} in 2+1 Minkowski spacetime. For each
sprinkled y, we count it as a link from the root iff its open Alexandrov
interval I(0,y) contains no other sprinkled event.

The benchmark compares the observed link proper-time profile against the
exact finite-cone regulator law and, separately, the event-centred product-
window law. It uses coordinates only for generation and the exact scoring
oracle; this is a controlled statistical-mechanics reproduction, not an
intrinsic causal-set reconstruction algorithm.

The candidate search truncates at dimensionless proper time s=5.5. The
Poisson upper bound on any omitted link is E[N_points] exp(-5.5^3), recorded
in the receipt; this is far below double precision for the tested windows.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
import math
import platform
import time
from pathlib import Path

import numpy as np
from scipy.integrate import quad
from scipy.special import gamma, gammainc
try:
    from numba import njit
except Exception:  # pragma: no cover - slow but exact fallback
    njit = None

BASE_SEED = 20261217
V2 = math.pi / 12.0
DILATION = V2 ** (1.0 / 3.0)
CHI_C = 1.5
S_C = 3.0
S_EVAL_MAX = 5.5
DEFAULT_THATS = (3.0, 5.0, 8.0, 10.0)
DEFAULT_REPLICATES = 50
BIN_WIDTH = 0.25


def sample_future_cone(that: float, rng: np.random.Generator):
    """Poisson process of unit density in {0<t<T, |x|<t} in 2+1D."""
    T = that / DILATION
    mean_n = math.pi * T**3 / 3.0
    n = int(rng.poisson(mean_n))
    u_t = rng.random(n)
    t = T * np.cbrt(u_t)
    r = t * np.sqrt(rng.random(n))
    theta = 2.0 * math.pi * rng.random(n)
    x = r * np.cos(theta)
    y = r * np.sin(theta)
    tau = np.sqrt(np.maximum(0.0, t*t-r*r))
    s = tau * DILATION
    beta = np.minimum(r / t, 1.0 - 1e-15)
    chi = np.arctanh(beta)
    return t, x, y, s, chi, mean_n


def _link_mask_python(t, x, y, candidate_indices):
    n = len(t)
    out = np.zeros(len(candidate_indices), dtype=np.bool_)
    for k, i in enumerate(candidate_indices):
        ti, xi, yi = t[i], x[i], y[i]
        linked = True
        for j in range(n):
            if j == i:
                continue
            tj = t[j]
            if tj <= 0.0 or tj >= ti:
                continue
            if x[j]*x[j] + y[j]*y[j] >= tj*tj:
                continue
            dx, dy = xi-x[j], yi-y[j]
            dt = ti-tj
            if dx*dx + dy*dy < dt*dt:
                linked = False
                break
        out[k] = linked
    return out


if njit is not None:
    @njit(cache=False)
    def _link_mask_numba(t, x, y, candidate_indices):
        n = len(t)
        out = np.zeros(len(candidate_indices), dtype=np.bool_)
        for k in range(len(candidate_indices)):
            i = candidate_indices[k]
            ti, xi, yi = t[i], x[i], y[i]
            linked = True
            for j in range(n):
                if j == i:
                    continue
                tj = t[j]
                if tj <= 0.0 or tj >= ti:
                    continue
                if x[j]*x[j] + y[j]*y[j] >= tj*tj:
                    continue
                dx, dy = xi-x[j], yi-y[j]
                dt = ti-tj
                if dx*dx + dy*dy < dt*dt:
                    linked = False
                    break
            out[k] = linked
        return out
else:  # pragma: no cover
    _link_mask_numba = None


def link_mask(t, x, y, candidate_indices):
    if _link_mask_numba is not None:
        return _link_mask_numba(t, x, y, candidate_indices)
    return _link_mask_python(t, x, y, candidate_indices)


def p_finite_cone(s: float, that: float) -> float:
    if s <= 0.0 or s >= that:
        return 0.0
    return 2.0 * math.pi * (that*s - s*s) * math.exp(-s**3) / finite_cone_Z(that)


def finite_cone_Z(that: float) -> float:
    lower_gamma_23 = gamma(2.0/3.0) * gammainc(2.0/3.0, that**3)
    lower_gamma_1 = 1.0 - math.exp(-(that**3))
    return (2.0 * math.pi / 3.0) * (that*lower_gamma_23 - lower_gamma_1)


def p_invariant_intensity(s: float) -> float:
    if s <= 0.0:
        return 0.0
    return 3.0 * s*s * math.exp(-s**3)


def p_finite_cone_limit(s: float) -> float:
    if s <= 0.0:
        return 0.0
    return 3.0 / gamma(2.0/3.0) * s * math.exp(-s**3)


def p_product_window(s: float) -> float:
    if s <= 0.0 or s >= S_C:
        return 0.0
    return 3.0 * s*s * math.exp(-s**3) / (1.0 - math.exp(-S_C**3))


def integrate_bins(edges, density_fn):
    probs = []
    for a, b in zip(edges[:-1], edges[1:]):
        val, _ = quad(density_fn, float(a), float(b), epsabs=1e-12, epsrel=1e-10, limit=100)
        probs.append(max(0.0, val))
    probs = np.asarray(probs, dtype=float)
    if probs.sum() > 0:
        probs /= probs.sum()
    return probs


def tv_distance(p, q):
    return 0.5 * float(np.abs(np.asarray(p)-np.asarray(q)).sum())


def bootstrap_pooled_tv(rep_hist, expected, rng, draws=3000):
    rep_hist = np.asarray(rep_hist, dtype=float)
    n = len(rep_hist)
    if n == 0:
        return float('nan'), float('nan'), float('nan')
    tvs = np.empty(draws)
    for b in range(draws):
        idx = rng.integers(0, n, n)
        pooled = rep_hist[idx].sum(axis=0)
        obs = pooled / pooled.sum() if pooled.sum() else np.zeros_like(pooled)
        tvs[b] = tv_distance(obs, expected)
    return float(np.median(tvs)), float(np.quantile(tvs, 0.025)), float(np.quantile(tvs, 0.975))


def sha256(path: Path):
    h = hashlib.sha256()
    with path.open('rb') as f:
        for block in iter(lambda: f.read(1 << 20), b''):
            h.update(block)
    return h.hexdigest()


def run(out_dir: Path, replicates: int, thats: tuple[float, ...], bootstrap_draws: int):
    out_dir.mkdir(parents=True, exist_ok=True)
    seed_base = BASE_SEED
    edges = np.arange(0.0, S_EVAL_MAX + BIN_WIDTH/2, BIN_WIDTH)
    if edges[-1] < S_EVAL_MAX - 1e-10:
        edges = np.append(edges, S_EVAL_MAX)
    finite_rows, product_rows, links_rows, hist_rows, theory_rows = [], [], [], [], []
    started = time.perf_counter()
    total_points = 0
    omitted_link_bounds = []
    product_hist_by_T = {}

    for that in thats:
        pT = integrate_bins(edges, lambda s, T=that: p_finite_cone(s, T))
        pintensity = integrate_bins(edges, p_invariant_intensity)
        pcone_limit = integrate_bins(edges, p_finite_cone_limit)
        for j, (a, b) in enumerate(zip(edges[:-1], edges[1:])):
            theory_rows.append({
                'that': that, 'bin_lo': a, 'bin_hi': b,
                'finite_cone_probability': pT[j],
                'invariant_intensity_probability_eq11': pintensity[j],
                'constant_time_cone_limit_probability_eq19': pcone_limit[j],
                'finite_vs_invariant_intensity_abs_bin_difference': abs(pT[j]-pintensity[j]),
                'finite_vs_cone_limit_abs_bin_difference': abs(pT[j]-pcone_limit[j]),
            })

    for that in thats:
        pT = integrate_bins(edges, lambda s, T=that: p_finite_cone(s, T))
        pintensity = integrate_bins(edges, p_invariant_intensity)
        pcone_limit = integrate_bins(edges, p_finite_cone_limit)
        product_eligible = that >= S_C * math.cosh(CHI_C)
        pprod = integrate_bins(edges, p_product_window) if product_eligible else None
        finite_hist_reps = []
        product_hist_reps = []
        finite_link_total = 0
        product_link_total = 0
        candidate_total = 0
        n_total = 0

        for rep in range(replicates):
            seed = seed_base + int(round(that*1000))*100_000 + rep
            rng = np.random.default_rng(seed)
            t, x, y, s, chi, mean_n = sample_future_cone(that, rng)
            n = len(t)
            total_points += n
            n_total += n
            omitted_link_bound = mean_n * math.exp(-(S_EVAL_MAX**3))
            omitted_link_bounds.append(omitted_link_bound)

            cands = np.flatnonzero(s <= S_EVAL_MAX)
            candidate_total += len(cands)
            is_link = link_mask(t, x, y, cands)
            link_global = cands[is_link]
            link_s = s[link_global]
            link_chi = chi[link_global]
            finite_counts, _ = np.histogram(link_s, bins=edges)
            finite_hist_reps.append(finite_counts.astype(np.int64))
            finite_link_total += int(len(link_s))

            finite_rows.append({
                'dimension_spatial': 2, 'that': that, 'replicate': rep,
                'seed': seed, 'poisson_mean_points': mean_n, 'points_realized': n,
                'evaluated_candidates_s_le_5_5': len(cands),
                'links_found_s_le_5_5': len(link_s),
                'links_with_s_gt_5_5_expected_upper_bound': omitted_link_bound,
                'candidate_cutoff_s': S_EVAL_MAX,
                'finite_cone_link_profile_TV_to_exact_pT': np.nan,
            })
            for s_val, chi_val in zip(link_s, link_chi):
                links_rows.append({'that': that, 'replicate': rep, 's': s_val, 'chi': chi_val,
                                   'in_product_window': bool(product_eligible and s_val < S_C and chi_val < CHI_C)})

            if product_eligible:
                pmask = (link_s < S_C) & (link_chi < CHI_C)
                ps = link_s[pmask]
                ph, _ = np.histogram(ps, bins=edges)
                product_hist_reps.append(ph.astype(np.int64))
                product_link_total += len(ps)
                product_rows.append({
                    'dimension_spatial': 2, 'that_outer_cone': that, 'replicate': rep,
                    'seed': seed, 'poisson_mean_points': mean_n, 'points_realized': n,
                    'candidate_window_s_lt_3_chi_lt_1_5': int(np.sum((s < S_C) & (chi < CHI_C))),
                    'product_window_links': int(len(ps)),
                    'expected_product_window_links_per_root': (2*math.pi*(math.cosh(CHI_C)-1)/(3*V2))
                        *(1-math.exp(-S_C**3)),
                    'product_window_TV_to_exact_p': np.nan,
                })

        finite_hist = np.sum(np.asarray(finite_hist_reps), axis=0)
        finite_emp = finite_hist / finite_hist.sum() if finite_hist.sum() else np.zeros_like(finite_hist, dtype=float)
        finite_tv = tv_distance(finite_emp, pT)
        finite_vs_invariant_tv = tv_distance(pT, pintensity)
        finite_vs_cone_limit_tv = tv_distance(pT, pcone_limit)
        bmed, blo, bhi = bootstrap_pooled_tv(finite_hist_reps, pT,
                                             np.random.default_rng(seed_base+int(that*777)), bootstrap_draws)
        hist_rows.append({
            'profile': 'finite_cone', 'that': that, 'replicates': replicates,
            'links_pooled': int(finite_hist.sum()), 'TV_observed_to_exact': finite_tv,
            'bootstrap_TV_median': bmed, 'bootstrap_TV_2_5pct': blo,
            'bootstrap_TV_97_5pct': bhi,
            'analytic_TV_exact_pT_to_invariant_intensity_eq11': finite_vs_invariant_tv,
            'analytic_TV_exact_pT_to_finite_cone_limit_eq19': finite_vs_cone_limit_tv,
            'expected_finite_cone_distribution': 'p_T(s) proportional to (T*s-s^2)*exp(-s^3)',
        })
        for r in finite_rows[-replicates:]:
            r['finite_cone_link_profile_TV_to_exact_pT'] = finite_tv

        if product_eligible:
            phist = np.sum(np.asarray(product_hist_reps), axis=0)
            pemp = phist / phist.sum() if phist.sum() else np.zeros_like(phist, dtype=float)
            ptv = tv_distance(pemp, pprod)
            pbmed, pblo, pbhi = bootstrap_pooled_tv(product_hist_reps, pprod,
                                                    np.random.default_rng(seed_base+int(that*991)), bootstrap_draws)
            hist_rows.append({
                'profile': 'product_window', 'that': that, 'replicates': replicates,
                'links_pooled': int(phist.sum()), 'TV_observed_to_exact': ptv,
                'bootstrap_TV_median': pbmed, 'bootstrap_TV_2_5pct': pblo,
                'bootstrap_TV_97_5pct': pbhi,
                'analytic_TV_product_window_to_constant_time_cone_limit_eq19': tv_distance(pprod, pcone_limit),
                'expected_finite_cone_distribution': 'p_PW(s)=3*s^2*exp(-s^3)/(1-exp(-3^3)), 0<s<3',
            })
            for r in product_rows[-replicates:]:
                if r['that_outer_cone'] == that:
                    r['product_window_TV_to_exact_p'] = ptv
            product_hist_by_T[that] = np.asarray(product_hist_reps, dtype=np.int64)

    outer_comparison_rows = []
    eligible_Ts = sorted(product_hist_by_T)
    for ia, Ta in enumerate(eligible_Ts):
        for Tb in eligible_Ts[ia+1:]:
            A = product_hist_by_T[Ta]
            B = product_hist_by_T[Tb]
            pa = A.sum(axis=0) / A.sum()
            pb = B.sum(axis=0) / B.sum()
            observed_tv = tv_distance(pa, pb)
            rng_cmp = np.random.default_rng(seed_base + int(Ta*1009) + int(Tb*2027))
            boot_tv = np.empty(bootstrap_draws)
            for bi in range(bootstrap_draws):
                aa = A[rng_cmp.integers(0, len(A), len(A))].sum(axis=0)
                bb = B[rng_cmp.integers(0, len(B), len(B))].sum(axis=0)
                boot_tv[bi] = tv_distance(aa/aa.sum(), bb/bb.sum())
            outer_comparison_rows.append({
                'outer_T_hat_A': Ta, 'outer_T_hat_B': Tb,
                'replicates_each': len(A), 'product_links_A': int(A.sum()),
                'product_links_B': int(B.sum()),
                'empirical_TV_between_product_profiles': observed_tv,
                'bootstrap_TV_median': float(np.median(boot_tv)),
                'bootstrap_TV_2_5pct': float(np.quantile(boot_tv, 0.025)),
                'bootstrap_TV_97_5pct': float(np.quantile(boot_tv, 0.975)),
                'interpretation': 'descriptive two-sample profile distance; positive TV is expected under finite sampling and is not a p-value',
            })

    elapsed = time.perf_counter()-started
    def write_csv(name, rows):
        path = out_dir/name
        if not rows:
            path.write_text('', encoding='utf-8')
            return path
        keys = list(dict.fromkeys(key for row in rows for key in row.keys()))
        with path.open('w', newline='', encoding='utf-8') as f:
            w = csv.DictWriter(f, fieldnames=keys)
            w.writeheader(); w.writerows(rows)
        return path

    outputs = [
        write_csv('finite_cone_replicates.csv', finite_rows),
        write_csv('product_window_replicates.csv', product_rows),
        write_csv('observed_link_samples.csv', links_rows),
        write_csv('profile_summary.csv', hist_rows),
        write_csv('analytic_bin_probabilities.csv', theory_rows),
        write_csv('product_window_outer_comparison.csv', outer_comparison_rows),
    ]
    receipt = {
        'benchmark': 'SSRB-v0.6 finite-window link-bias reproduction',
        'status': 'executed_python_reference',
        'benchmark_code_sha256': sha256(Path(__file__).resolve()),
        'dimension_spatial': 2,
        'spacetime': '2+1 Minkowski',
        'rho': 1.0,
        'alexandrov_volume_coefficient': V2,
        'dimensionless_proper_time': 's=tau*(rho*V2)^(1/3)',
        'finite_cone_regulator': 'R_T=J+(0) intersect {t<T}',
        'finite_cone_expected_density': 'p_T(s) proportional to s^2 exp(-s^3) V_H(arcosh(T_hat/s))',
        'finite_cone_2plus1_simplification': 'p_T(s) proportional to (T_hat*s-s^2) exp(-s^3)',
        'invariant_intensity_profile_eq11': 'q(s)=3*s^2*exp(-s^3)',
        'constant_time_cone_asymptotic_limit_eq19': 'p(s)=3/Gamma(2/3)*s*exp(-s^3)',
        'product_window': {'s_cut': S_C, 'chi_cut': CHI_C,
                           'expected_profile': '3*s^2*exp(-s^3)/(1-exp(-s_cut^3))'},
        'outer_cone_dimensionless_T_values': list(thats),
        'replicates_per_outer_T': replicates,
        'seed_base': seed_base,
        'evaluated_candidate_cutoff_s': S_EVAL_MAX,
        'omitted_link_expected_count_upper_bound_max': max(omitted_link_bounds) if omitted_link_bounds else None,
        'points_generated_total': total_points,
        'runtime_seconds': elapsed,
        'accelerator': 'Numba nopython kernel' if _link_mask_numba is not None else 'Python exact fallback',
        'python': platform.python_version(), 'numpy': np.__version__,
        'scipy': __import__('scipy').__version__,
        'limitations': [
            'This is a controlled 2+1D Poisson/Palm benchmark, not a full causal-set quantum-gravity simulation.',
            'Coordinates are used by the exact generator/scorer; no claim of intrinsic reconstruction is made.',
            'The product-window profile is an event-centred estimator with explicit regulator; it is not a probability law for a uniformly chosen link in the infinite causal set.',
            'No curved-spacetime, interacting-field, or d’Alembertian convergence claim is tested here.',
        ],
        'product_window_outer_regulator_comparisons': len(outer_comparison_rows),
        'output_sha256': {p.name: sha256(p) for p in outputs},
    }
    (out_dir/'finite_window_link_bias_receipt.json').write_text(json.dumps(receipt, indent=2, sort_keys=True)+'\n', encoding='utf-8')
    return receipt


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out-dir', type=Path, default=Path('results'))
    ap.add_argument('--replicates', type=int, default=DEFAULT_REPLICATES)
    ap.add_argument('--thats', type=float, nargs='+', default=list(DEFAULT_THATS))
    ap.add_argument('--bootstrap-draws', type=int, default=3000)
    args = ap.parse_args()
    if args.replicates < 2 or any(t <= 0 for t in args.thats):
        ap.error('replicates must be >=2 and all T_hat values must be positive')
    receipt = run(args.out_dir, args.replicates, tuple(args.thats), args.bootstrap_draws)
    print(json.dumps(receipt, indent=2, sort_keys=True))

if __name__ == '__main__':
    main()
