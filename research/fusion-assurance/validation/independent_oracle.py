#!/usr/bin/env python3
"""Independent scalar oracle for the Rust fusion-assurance golden cases.

Synthetic arithmetic verification only. This script does not ingest experimental
fusion data and cannot validate a physical fusion model.
"""
from __future__ import annotations

import math
import unittest

HOURS_PER_YEAR = 8760.0
SECONDS_PER_HOUR = 3600.0
MJ_PER_MWH = 3600.0


def annual_energy(*, yield_mj: float, target_mj: float = 10.0,
                  success: float = 0.8, capture: float = 0.9,
                  thermal_eff: float = 0.4, export_eff: float = 1.0,
                  driver_eff: float = 0.5, target_factory_kwh: float = 5.0,
                  other_kwh: float = 0.0, rate_hz: float = 1.0,
                  uptime: float = 0.5, aux_online_mwe: float = 5.0,
                  aux_offline_mwe: float = 1.0) -> dict[str, float]:
    vals = (yield_mj, target_mj, success, capture, thermal_eff, export_eff,
            driver_eff, target_factory_kwh, other_kwh, rate_hz, uptime,
            aux_online_mwe, aux_offline_mwe)
    if not all(math.isfinite(x) for x in vals):
        raise ValueError("non-finite input")
    if any(x < 0 for x in (yield_mj, target_mj, target_factory_kwh,
                           other_kwh, rate_hz, aux_online_mwe, aux_offline_mwe)):
        raise ValueError("negative physical input")
    if target_mj <= 0 or driver_eff <= 0:
        raise ValueError("strictly positive target energy and driver efficiency required")
    if not all(0 <= x <= 1 for x in
               (success, capture, thermal_eff, export_eff, driver_eff, uptime)):
        raise ValueError("fraction outside [0,1]")

    operating_hours = HOURS_PER_YEAR * uptime
    attempts = rate_hz * SECONDS_PER_HOUR * operating_hours
    successful = attempts * success
    q_success = yield_mj / target_mj
    q_expected = success * q_success
    fusion_mwh = successful * yield_mj / MJ_PER_MWH
    gross_electric_mwh = fusion_mwh * capture * thermal_eff
    delivered_mwh = gross_electric_mwh * export_eff
    driver_mwh = attempts * (target_mj / driver_eff) / MJ_PER_MWH
    factory_mwh = attempts * target_factory_kwh / 1000.0
    other_mwh = attempts * other_kwh / 1000.0
    online_aux_mwh = aux_online_mwe * operating_hours
    offline_aux_mwh = aux_offline_mwe * (HOURS_PER_YEAR - operating_hours)
    consumed_mwh = driver_mwh + factory_mwh + other_mwh + online_aux_mwh + offline_aux_mwh
    net_mwh = delivered_mwh - consumed_mwh
    values = (attempts, successful, q_success, q_expected, fusion_mwh,
              gross_electric_mwh, delivered_mwh, driver_mwh, factory_mwh,
              other_mwh, online_aux_mwh, offline_aux_mwh, consumed_mwh, net_mwh)
    if not all(math.isfinite(x) for x in values):
        raise ValueError("computed energy result overflowed")
    return {
        "annual_attempts": attempts,
        "conditional_target_gain": q_success,
        "expected_target_gain_per_attempt": q_expected,
        "gross_electric_generation_mwh": gross_electric_mwh,
        "driver_electricity_mwh": driver_mwh,
        "target_factory_electricity_mwh": factory_mwh,
        "online_auxiliary_electricity_mwh": online_aux_mwh,
        "offline_auxiliary_electricity_mwh": offline_aux_mwh,
        "total_electricity_consumed_mwh": consumed_mwh,
        "net_grid_export_mwh": net_mwh,
    }


def beta_two_channel(lambda_per_h: float, mission_h: float, beta: float) -> float:
    if not all(math.isfinite(x) for x in (lambda_per_h, mission_h, beta)):
        raise ValueError("non-finite input")
    if lambda_per_h < 0 or mission_h < 0 or not 0 <= beta <= 1:
        raise ValueError("invalid reliability input")
    q_independent = math.exp(-(1.0 - beta) * lambda_per_h * mission_h)
    p_at_least_one = 2.0 * q_independent - q_independent * q_independent
    p_no_common_shock = math.exp(-beta * lambda_per_h * mission_h)
    return min(1.0, max(0.0, p_no_common_shock * p_at_least_one))


def one_experiment_evsi() -> dict[str, float]:
    prior = (0.5, 0.5)
    utilities = ((100.0, -80.0), (0.0, 0.0))
    likelihoods = ((0.9, 0.2), (0.1, 0.8))
    prior_utilities = [sum(u * p for u, p in zip(action, prior)) for action in utilities]
    prior_best = max(prior_utilities)
    expected_post = 0.0
    for likelihood in likelihoods:
        p_outcome = sum(p * l for p, l in zip(prior, likelihood))
        posterior = tuple(p * l / p_outcome for p, l in zip(prior, likelihood))
        action_values = [sum(u * p for u, p in zip(action, posterior)) for action in utilities]
        expected_post += p_outcome * max(action_values)
    gross = expected_post - prior_best
    net = gross - 5.0
    return {"gross_evsi": gross, "net_evsi": net, "net_evsi_per_hour": net / 2.0}



def elliptic_k_e(m: float) -> tuple[float, float]:
    if not math.isfinite(m) or not 0.0 <= m < 1.0:
        raise ValueError("elliptic parameter must be in [0,1)")
    if m == 0.0:
        return math.pi / 2.0, math.pi / 2.0
    a, b = 1.0, math.sqrt(1.0 - m)
    correction, weight = 0.5 * m, 1.0
    converged = False
    for _ in range(64):
        c = 0.5 * (a - b)
        if abs(c) <= 2.0 * math.ulp(1.0) * a:
            converged = True
            break
        correction += weight * c * c
        weight *= 2.0
        a, b = 0.5 * (a + b), math.sqrt(a * b)
    if not converged:
        raise ValueError("AGM failed to converge")
    k = math.pi / (2.0 * a)
    e = k * (1.0 - correction)
    if not all(math.isfinite(x) and x > 0 for x in (k, e)):
        raise ValueError("invalid elliptic integral")
    return k, e


def circular_loop_psi(r: float, z: float, a: float, zc: float,
                       current: float, turns: int = 1) -> float:
    mu0 = 4.0e-7 * math.pi
    if not all(math.isfinite(x) for x in (r, z, a, zc, current)):
        raise ValueError("non-finite loop input")
    if r < 0.0 or a <= 0.0 or turns <= 0:
        raise ValueError("invalid loop geometry or turns")
    if r == 0.0 or current == 0.0:
        return 0.0
    denominator = (a + r) ** 2 + (z - zc) ** 2
    m = 4.0 * a * r / denominator
    if not math.isfinite(m) or not 0.0 <= m < 1.0:
        raise ValueError("singular or invalid filament evaluation")
    if m == 0.0:
        return 0.0
    if m < 1.0e-5:
        bracket = math.pi * m * m * (
            1.0 / 16.0 + m * (3.0 / 64.0 + m * (75.0 / 2048.0))
        )
    else:
        k, e = elliptic_k_e(m)
        bracket = (2.0 - m) * k - 2.0 * e
    # FEC and Grad-Shafranov use psi = R*A_phi in Wb/rad, not total linked flux.
    result = (mu0 / (2.0 * math.pi)) * current * turns * math.sqrt(a * r) * bracket / math.sqrt(m)
    if not math.isfinite(result):
        raise ValueError("non-finite loop psi")
    return result




GAUSS_LEGENDRE = {
    2: [(-0.5773502691896257, 1.0), (0.5773502691896257, 1.0)],
    4: [
        (-0.8611363115940526, 0.34785484513745385),
        (-0.3399810435848563, 0.6521451548625461),
        (0.3399810435848563, 0.6521451548625461),
        (0.8611363115940526, 0.34785484513745385),
    ],
    8: [
        (-0.9602898564975363, 0.1012285362903763),
        (-0.7966664774136267, 0.2223810344533745),
        (-0.5255324099163290, 0.3137066458778873),
        (-0.1834346424956498, 0.3626837833783620),
        (0.1834346424956498, 0.3626837833783620),
        (0.5255324099163290, 0.3137066458778873),
        (0.7966664774136267, 0.2223810344533745),
        (0.9602898564975363, 0.1012285362903763),
    ],
    16: [
        (-0.9894009349916499, 0.027152459411754176),
        (-0.9445750230732326, 0.062253523938647456),
        (-0.8656312023878318, 0.0951585116824926),
        (-0.7554044083550030, 0.12462897125553407),
        (-0.6178762444026438, 0.1495959888165767),
        (-0.45801677765722737, 0.16915651939500265),
        (-0.2816035507792589, 0.18260341504492364),
        (-0.09501250983763744, 0.18945061045506864),
        (0.09501250983763744, 0.18945061045506864),
        (0.2816035507792589, 0.18260341504492364),
        (0.45801677765722737, 0.16915651939500265),
        (0.6178762444026438, 0.1495959888165767),
        (0.7554044083550030, 0.12462897125553407),
        (0.8656312023878318, 0.0951585116824926),
        (0.9445750230732326, 0.062253523938647456),
        (0.9894009349916499, 0.027152459411754176),
    ],
}


def rectangular_coil_psi(r: float, z: float, *, center_r: float, center_z: float,
                          width: float, height: float, ampere_turns: float,
                          angle1_deg: float = 0.0, angle2_deg: float = 0.0,
                          order: int = 8) -> float:
    values = (r, z, center_r, center_z, width, height, ampere_turns,
              angle1_deg, angle2_deg)
    if not all(math.isfinite(x) for x in values):
        raise ValueError("non-finite rectangular-coil input")
    if r < 0.0 or width <= 0.0 or height <= 0.0 or center_r - width / 2 <= 0.0:
        raise ValueError("invalid rectangular-coil geometry")
    if abs(angle2_deg) > 1e-12:
        raise ValueError("AF2 unsupported")
    if order not in GAUSS_LEGENDRE:
        raise ValueError("unsupported quadrature order")
    if r == 0.0 or ampere_turns == 0.0:
        return 0.0

    shear = math.tan(math.radians(angle1_deg))
    half_w, half_h = width / 2.0, height / 2.0
    eval_u = r - center_r
    eval_v = z - center_z - eval_u * shear
    usegs = [(-half_w, half_w)]
    vsegs = [(-half_h, half_h)]
    if -half_w < eval_u < half_w:
        usegs = [(-half_w, eval_u), (eval_u, half_w)]
    if -half_h < eval_v < half_h:
        vsegs = [(-half_h, eval_v), (eval_v, half_h)]

    total = 0.0
    for ulo, uhi in usegs:
        umid, uhalf = (ulo + uhi) / 2.0, (uhi - ulo) / 2.0
        for vlo, vhi in vsegs:
            vmid, vhalf = (vlo + vhi) / 2.0, (vhi - vlo) / 2.0
            for gx, wx in GAUSS_LEGENDRE[order]:
                u = umid + uhalf * gx
                source_r = center_r + u
                for gy, wy in GAUSS_LEGENDRE[order]:
                    v = vmid + vhalf * gy
                    source_z = center_z + v + u * shear
                    d_ni = ampere_turns * (uhalf * vhalf / (width * height)) * wx * wy
                    total += circular_loop_psi(r, z, source_r, source_z, d_ni)
    if not math.isfinite(total):
        raise ValueError("non-finite rectangular-coil psi")
    return total






def shot_conformal_quantile(scores: list[float], alpha: float) -> tuple[float, int]:
    """Independent split-conformal order statistic for one score per shot."""
    if not math.isfinite(alpha) or not 0.0 < alpha < 1.0:
        raise ValueError("alpha must lie in (0,1)")
    if not scores or any(not math.isfinite(score) or score < 0.0 for score in scores):
        raise ValueError("one finite nonnegative score per calibration shot is required")
    rank = math.ceil((len(scores) + 1) * (1.0 - alpha))
    if rank > len(scores):
        return math.inf, rank
    return sorted(scores)[rank - 1], rank


def grad_shafranov_residuals(psi, r_grid, z_grid, pprime, ffprime):
    """Independent centered-difference GS residual samples on a uniform grid.

    psi is R*A_phi in Wb/rad; pprime is Pa/Wb; ffprime is T^2*m^2/Wb.
    """
    if len(r_grid) < 3 or len(z_grid) < 3:
        raise ValueError("grid must be at least 3x3")
    nr, nz = len(r_grid), len(z_grid)
    maps = (psi, pprime, ffprime)
    if any(len(matrix) != nz or any(len(row) != nr for row in matrix) for matrix in maps):
        raise ValueError("map dimensions do not match grid")
    if any(not math.isfinite(v) for matrix in maps for row in matrix for v in row):
        raise ValueError("non-finite map")
    drs = [b - a for a, b in zip(r_grid, r_grid[1:])]
    dzs = [b - a for a, b in zip(z_grid, z_grid[1:])]
    dr, dz = drs[0], dzs[0]
    if dr <= 0 or dz <= 0 or any(abs(step-dr) > 1e-4*abs(dr) for step in drs):
        raise ValueError("R grid must be uniform and increasing")
    if any(abs(step-dz) > 1e-4*abs(dz) for step in dzs):
        raise ValueError("Z grid must be uniform and increasing")
    if any(not math.isfinite(r) or r <= 0 for r in r_grid):
        raise ValueError("R must be finite and positive")
    mu0 = 4.0e-7 * math.pi
    residuals = []
    for j in range(1, nz-1):
        for i in range(1, nr-1):
            center = psi[j][i]
            d1r = (psi[j][i+1] - psi[j][i-1]) / (2.0*dr)
            d2r = (psi[j][i+1] - 2.0*center + psi[j][i-1]) / (dr*dr)
            d2z = (psi[j+1][i] - 2.0*center + psi[j-1][i]) / (dz*dz)
            delta_star = d2r - d1r/r_grid[i] + d2z
            source = mu0*r_grid[i]*r_grid[i]*pprime[j][i] + ffprime[j][i]
            residual = delta_star + source
            if not all(math.isfinite(v) for v in (delta_star, source, residual)):
                raise ValueError("non-finite GS residual")
            residuals.append(residual)
    return residuals



def inject_channel_fault(values: list[float], *, kind: str, start: int,
                         stop: int, magnitude: float = 0.0) -> list[float | None]:
    """Deterministic single-channel fault injection for synthetic audit fixtures.

    The helper is deliberately independent of experimental data. 'start' is
    inclusive and 'stop' exclusive. Dropout is represented by None.
    """
    if not values or any(not math.isfinite(x) for x in values):
        raise ValueError("finite non-empty source values required")
    if not (0 <= start < stop <= len(values)):
        raise ValueError("fault interval must be a non-empty in-range slice")
    if not math.isfinite(magnitude):
        raise ValueError("fault magnitude must be finite")
    result: list[float | None] = list(values)
    for index in range(start, stop):
        original = values[index]
        if kind == "gain":
            changed = original * magnitude
        elif kind == "offset":
            changed = original + magnitude
        elif kind == "drift":
            fraction = (index - start + 1) / (stop - start)
            changed = original + magnitude * fraction
        elif kind == "stuck":
            changed = magnitude
        elif kind == "dropout":
            result[index] = None
            continue
        elif kind == "replay":
            changed = values[max(0, start - 1)]
        else:
            raise ValueError("unsupported fault kind")
        if not math.isfinite(changed):
            raise ValueError("fault injection produced non-finite sample")
        result[index] = changed
    return result


def has_sustained_excursion(values: list[float | None], reference: float, *,
                            threshold: float, min_run: int) -> bool:
    """Simple registered threshold monitor used only by synthetic controls."""
    if not math.isfinite(reference) or not math.isfinite(threshold) or threshold < 0:
        raise ValueError("invalid reference or threshold")
    if min_run <= 0:
        raise ValueError("min_run must be positive")
    run = 0
    for value in values:
        if value is not None and math.isfinite(value) and abs(value - reference) >= threshold:
            run += 1
            if run >= min_run:
                return True
        else:
            run = 0
    return False


class GoldenCases(unittest.TestCase):
    def test_shot_grouped_conformal_finite_sample_rank(self) -> None:
        quantile, rank = shot_conformal_quantile([float(x) for x in range(1, 20)], 0.05)
        self.assertEqual(rank, 19)
        self.assertEqual(quantile, 19.0)

    def test_shot_grouped_conformal_small_sample_is_vacuous(self) -> None:
        quantile, rank = shot_conformal_quantile([float(x) for x in range(1, 11)], 0.05)
        self.assertEqual(rank, 11)
        self.assertTrue(math.isinf(quantile))

    def test_shot_grouped_conformal_rejects_bad_inputs(self) -> None:
        with self.assertRaises(ValueError):
            shot_conformal_quantile([], 0.05)
        with self.assertRaises(ValueError):
            shot_conformal_quantile([1.0, math.nan], 0.05)
        with self.assertRaises(ValueError):
            shot_conformal_quantile([1.0, 2.0], 1.0)


    def test_energy_and_failed_attempt_charges(self) -> None:
        low = annual_energy(yield_mj=100.0)
        self.assertAlmostEqual(low["annual_attempts"], 15_768_000.0)
        self.assertAlmostEqual(low["conditional_target_gain"], 10.0)
        self.assertAlmostEqual(low["expected_target_gain_per_attempt"], 8.0)
        self.assertAlmostEqual(low["gross_electric_generation_mwh"], 126_144.0)
        self.assertAlmostEqual(low["driver_electricity_mwh"], 87_600.0)
        self.assertAlmostEqual(low["target_factory_electricity_mwh"], 78_840.0)
        self.assertAlmostEqual(low["net_grid_export_mwh"], -66_576.0)

    def test_high_yield_case(self) -> None:
        high = annual_energy(yield_mj=500.0)
        self.assertAlmostEqual(high["net_grid_export_mwh"], 438_000.0)

    def test_weighted_cvar_boundary(self) -> None:
        low = annual_energy(yield_mj=100.0)["net_grid_export_mwh"]
        high = annual_energy(yield_mj=500.0)["net_grid_export_mwh"]
        cvar = (0.02 * low + 0.03 * high) / 0.05
        self.assertAlmostEqual(cvar, 236_169.6)

    def test_beta_boundaries(self) -> None:
        lam, mission = 2.0e-5, 1000.0
        q = math.exp(-lam * mission)
        self.assertAlmostEqual(beta_two_channel(lam, mission, 0.0), 2*q-q*q)
        self.assertAlmostEqual(beta_two_channel(lam, mission, 1.0), q)

    def test_evsi(self) -> None:
        result = one_experiment_evsi()
        self.assertAlmostEqual(result["gross_evsi"], 27.0)
        self.assertAlmostEqual(result["net_evsi"], 22.0)
        self.assertAlmostEqual(result["net_evsi_per_hour"], 11.0)

    def test_overflow_rejected(self) -> None:
        with self.assertRaises(ValueError):
            annual_energy(yield_mj=100.0, rate_hz=1.0e308)

    def test_invalid_probability_rejected(self) -> None:
        with self.assertRaises(ValueError):
            annual_energy(yield_mj=100.0, success=1.2)

    def test_grad_shafranov_manufactured_harmonic_and_source_cases(self) -> None:
        r = [1.0, 1.5, 2.0, 2.5, 3.0]
        z = [-1.0, -0.5, 0.0, 0.5, 1.0]
        zeros = [[0.0 for _ in r] for _ in z]
        harmonic = [[rv*rv*zv for rv in r] for zv in z]
        harmonic_residual = grad_shafranov_residuals(harmonic, r, z, zeros, zeros)
        self.assertLess(max(abs(value) for value in harmonic_residual), 1.0e-10)

        psi = [[rv*rv*zv*zv for rv in r] for zv in z]
        ffprime = [[-2.0*rv*rv for rv in r] for _ in z]
        residual = grad_shafranov_residuals(psi, r, z, zeros, ffprime)
        self.assertLess(max(abs(value) for value in residual), 1.0e-10)

    def test_grad_shafranov_reversed_source_sign_is_detected(self) -> None:
        r = [1.0, 1.5, 2.0, 2.5, 3.0]
        z = [-1.0, -0.5, 0.0, 0.5, 1.0]
        zeros = [[0.0 for _ in r] for _ in z]
        psi = [[rv*rv*zv*zv for rv in r] for zv in z]
        wrong_sign = [[2.0*rv*rv for rv in r] for _ in z]
        residual = grad_shafranov_residuals(psi, r, z, zeros, wrong_sign)
        self.assertGreater(max(abs(value) for value in residual), 1.0)


    def test_circular_loop_elliptic_reference(self) -> None:
        k, e = elliptic_k_e(0.5)
        self.assertAlmostEqual(k, 1.8540746773013717, places=14)
        self.assertAlmostEqual(e, 1.3506438810476753, places=14)

    def test_circular_loop_near_axis_field_limit(self) -> None:
        r, z, a, current = 1.0e-5, 0.2, 1.0, 100_000.0
        psi = circular_loop_psi(r, z, a, 0.0, current)
        inferred_bz = 2.0 * psi / (r * r)
        mu0 = 4.0e-7 * math.pi
        exact_bz = mu0 * current * a * a / (2.0 * (a * a + z * z) ** 1.5)
        self.assertLess(abs(inferred_bz - exact_bz) / exact_bz, 2.0e-5)

    def test_circular_loop_linearity_and_sign(self) -> None:
        base = circular_loop_psi(0.7, 0.3, 1.0, 0.0, 100_000.0, 1)
        doubled = circular_loop_psi(0.7, 0.3, 1.0, 0.0, 100_000.0, 2)
        reversed_current = circular_loop_psi(0.7, 0.3, 1.0, 0.0, -100_000.0, 1)
        self.assertAlmostEqual(doubled / base, 2.0, places=12)
        self.assertAlmostEqual(reversed_current / base, -1.0, places=12)

    def test_circular_loop_axis_and_filament_singularity(self) -> None:
        self.assertEqual(circular_loop_psi(0.0, 0.25, 1.0, 0.0, 100_000.0), 0.0)
        with self.assertRaises(ValueError):
            circular_loop_psi(1.0, 0.0, 1.0, 0.0, 100_000.0)




    def test_rectangular_coil_quadrature_convergence(self) -> None:
        kwargs = dict(
            center_r=1.5, center_z=0.0, width=0.4, height=0.2,
            ampere_turns=100_000.0, angle1_deg=30.0,
        )
        q2 = rectangular_coil_psi(1.1, 0.2, order=2, **kwargs)
        q4 = rectangular_coil_psi(1.1, 0.2, order=4, **kwargs)
        q8 = rectangular_coil_psi(1.1, 0.2, order=8, **kwargs)
        self.assertLess(abs(q4 - q8) / abs(q8), 1.0e-5)
        self.assertLess(abs(q4 - q8), abs(q2 - q8))

    def test_rectangular_coil_inside_winding_converges_at_order_16(self) -> None:
        kwargs = dict(
            center_r=1.5, center_z=0.0, width=0.4, height=0.2,
            ampere_turns=100_000.0, angle1_deg=0.0,
        )
        q8 = rectangular_coil_psi(1.5, 0.0999, order=8, **kwargs)
        q16 = rectangular_coil_psi(1.5, 0.0999, order=16, **kwargs)
        self.assertTrue(math.isfinite(q16))
        self.assertLess(abs(q8 - q16) / abs(q16), 5.0e-5)


    def test_rectangular_coil_inside_pack_and_at_quadrature_node(self) -> None:
        kwargs = dict(
            center_r=1.5, center_z=0.0, width=0.4, height=0.2,
            ampere_turns=100_000.0, angle1_deg=30.0,
        )
        centre = rectangular_coil_psi(1.5, 0.0, order=8, **kwargs)
        self.assertTrue(math.isfinite(centre))
        gx, gy = 0.3399810435848563, 0.1834346424956498
        r = 1.5 + 0.2 * gx
        z = 0.0 + 0.1 * gy + (r - 1.5) * math.tan(math.radians(30.0))
        node_value = rectangular_coil_psi(r, z, order=4, **kwargs)
        self.assertTrue(math.isfinite(node_value))

    def test_rectangular_coil_converges_to_thin_loop(self) -> None:
        r, z = 1.1, 0.25
        width, height = 1.0e-4, 1.0e-4
        ni = 100_000.0
        rect = rectangular_coil_psi(
            r, z, center_r=1.5, center_z=0.0, width=width, height=height,
            ampere_turns=ni, order=4,
        )
        loop = circular_loop_psi(r, z, 1.5, 0.0, ni)
        self.assertLess(abs(rect - loop) / abs(loop), 1.0e-6)

    def test_rectangular_af_reflection_symmetry(self) -> None:
        common = dict(center_r=1.5, center_z=0.0, width=0.4, height=0.2,
                      ampere_turns=100_000.0)
        upper = rectangular_coil_psi(1.1, 0.25, angle1_deg=30.0, order=8, **common)
        reflected = rectangular_coil_psi(1.1, -0.25, angle1_deg=-30.0, order=8, **common)
        self.assertAlmostEqual(upper, reflected, delta=1.0e-11 * max(abs(upper), 1.0))

    def test_rectangular_coil_af2_is_rejected(self) -> None:
        with self.assertRaises(ValueError):
            rectangular_coil_psi(
                1.1, 0.25, center_r=1.5, center_z=0.0, width=0.4, height=0.2,
                ampere_turns=100_000.0, angle2_deg=2.0, order=8,
            )


    def test_fault_injection_gain_offset_and_drift(self) -> None:
        source = [1.0, 2.0, 3.0, 4.0, 5.0]
        self.assertEqual(
            inject_channel_fault(source, kind="gain", start=1, stop=4, magnitude=0.5),
            [1.0, 1.0, 1.5, 2.0, 5.0],
        )
        self.assertEqual(
            inject_channel_fault(source, kind="offset", start=2, stop=4, magnitude=-1.0),
            [1.0, 2.0, 2.0, 3.0, 5.0],
        )
        self.assertEqual(
            inject_channel_fault(source, kind="drift", start=1, stop=3, magnitude=2.0),
            [1.0, 3.0, 5.0, 4.0, 5.0],
        )

    def test_fault_injection_stuck_dropout_and_replay(self) -> None:
        source = [10.0, 20.0, 30.0, 40.0]
        self.assertEqual(
            inject_channel_fault(source, kind="stuck", start=1, stop=3, magnitude=7.0),
            [10.0, 7.0, 7.0, 40.0],
        )
        self.assertEqual(
            inject_channel_fault(source, kind="dropout", start=1, stop=3),
            [10.0, None, None, 40.0],
        )
        self.assertEqual(
            inject_channel_fault(source, kind="replay", start=2, stop=4),
            [10.0, 20.0, 20.0, 20.0],
        )

    def test_fault_monitor_requires_sustained_excursion(self) -> None:
        self.assertFalse(has_sustained_excursion(
            [0.0, 5.0, 0.0, 5.0, 0.0], 0.0, threshold=3.0, min_run=2
        ))
        self.assertTrue(has_sustained_excursion(
            [0.0, 5.0, 6.0, 0.0], 0.0, threshold=3.0, min_run=2
        ))

    def test_fault_injection_invalid_inputs_fail_closed(self) -> None:
        with self.assertRaises(ValueError):
            inject_channel_fault([1.0, 2.0], kind="unknown", start=0, stop=1)
        with self.assertRaises(ValueError):
            inject_channel_fault([1.0, 2.0], kind="gain", start=1, stop=1, magnitude=0.5)
        with self.assertRaises(ValueError):
            inject_channel_fault([1.0, math.nan], kind="offset", start=0, stop=1)
        with self.assertRaises(ValueError):
            has_sustained_excursion([0.0], 0.0, threshold=1.0, min_run=0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
