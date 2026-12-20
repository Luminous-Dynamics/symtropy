#!/usr/bin/env python3
"""Independent standard-library-only verification of the 24-field mapping.

Implements the rigid-body assembly from the standard Meijaard 2007 benchmark
parameter set independently of the Rust code, then compares canonical M, C1,
K0 and K2 entries to the public three-decimal matrix table.

This is an analytic equation/reference check, not a physical bicycle test.
"""
from __future__ import annotations

import csv
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PARAMS = ROOT / "fixtures" / "meijaard2007-physical-parameters.csv"
TOLERANCE = 0.002

def read_parameters() -> dict[str, float]:
    with PARAMS.open(newline="", encoding="utf-8") as stream:
        return {row["name"]: float(row["value"]) for row in csv.DictReader(stream)}

def derive(p: dict[str, float]) -> dict[str, list[list[float]]]:
    g, c, w, lam = (p[k] for k in ("gravity_mps2", "trail_m", "wheelbase_m", "steer_axis_tilt_rad"))
    r_r, r_f = p["rear_wheel_radius_m"], p["front_wheel_radius_m"]
    m_b, m_f = p["rear_frame_mass_kg"], p["front_wheel_mass_kg"]
    m_h, m_r = p["front_assembly_mass_kg"], p["rear_wheel_mass_kg"]
    x_b, z_b = p["rear_frame_com_x_m"], p["rear_frame_com_z_m"]
    x_h, z_h = p["front_assembly_com_x_m"], p["front_assembly_com_z_m"]
    i_bxx, i_bxz, i_bzz = p["rear_frame_ixx_kg_m2"], p["rear_frame_ixz_kg_m2"], p["rear_frame_izz_kg_m2"]
    i_fxx, i_fyy = p["front_wheel_ixx_kg_m2"], p["front_wheel_iyy_kg_m2"]
    i_hxx, i_hxz, i_hzz = p["front_assembly_ixx_kg_m2"], p["front_assembly_ixz_kg_m2"], p["front_assembly_izz_kg_m2"]
    i_rxx, i_ryy = p["rear_wheel_ixx_kg_m2"], p["rear_wheel_iyy_kg_m2"]

    m_t = m_r + m_b + m_h + m_f
    x_t = (x_b * m_b + x_h * m_h + w * m_f) / m_t
    z_t = (-r_r * m_r + z_b * m_b + z_h * m_h - r_f * m_f) / m_t

    i_t_xx = i_rxx + i_bxx + i_hxx + i_fxx + m_r*r_r**2 + m_b*z_b**2 + m_h*z_h**2 + m_f*r_f**2
    i_t_xz = i_bxz + i_hxz - m_b*x_b*z_b - m_h*x_h*z_h + m_f*w*r_f
    i_t_zz = i_rxx + i_bzz + i_hzz + i_fxx + m_b*x_b**2 + m_h*x_h**2 + m_f*w**2

    m_a = m_h + m_f
    x_a = (x_h*m_h + w*m_f) / m_a
    z_a = (z_h*m_h - r_f*m_f) / m_a

    i_a_xx = i_hxx + i_fxx + m_h*(z_h-z_a)**2 + m_f*(r_f+z_a)**2
    i_a_xz = i_hxz - m_h*(x_h-x_a)*(z_h-z_a) + m_f*(w-x_a)*(r_f+z_a)
    i_a_zz = i_hzz + i_fxx + m_h*(x_h-x_a)**2 + m_f*(w-x_a)**2

    s, co = math.sin(lam), math.cos(lam)
    u_a = (x_a-w-c)*co - z_a*s
    i_a_ll = m_a*u_a**2 + i_a_xx*s**2 + 2*i_a_xz*s*co + i_a_zz*co**2
    i_a_lx = -m_a*u_a*z_a + i_a_xx*s + i_a_xz*co
    i_a_lz = m_a*u_a*x_a + i_a_xz*s + i_a_zz*co

    mu = c/w*co
    s_r, s_f = i_ryy/r_r, i_fyy/r_f
    s_t = s_r+s_f
    s_a = m_a*u_a + mu*m_t*x_t

    M = [
        [i_t_xx, i_a_lx + mu*i_t_xz],
        [i_a_lx + mu*i_t_xz, i_a_ll + 2*mu*i_a_lz + mu**2*i_t_zz],
    ]
    K0 = [[m_t*z_t, -s_a], [-s_a, -s_a*s]]
    K2 = [[0.0, (s_t-m_t*z_t)/w*co], [0.0, (s_a+s_f*s)/w*co]]
    c1_factor = mu*s_t + s_f*co
    C1 = [
        [0.0, c1_factor + i_t_xz/w*co - mu*m_t*z_t],
        [-c1_factor, i_a_lz/w*co + mu*(s_a+i_t_zz/w*co)],
    ]
    return {"M": M, "C1": C1, "K0": K0, "K2": K2}

def main() -> int:
    p = read_parameters()
    actual = derive(p)
    expected = {
        "M": [[80.817, 2.319], [2.319, 0.298]],
        "C1": [[0.0, 33.866], [-0.850, 1.685]],
        "K0": [[-80.950, -2.600], [-2.600, -0.803]],
        "K2": [[0.0, 76.597], [0.0, 2.654]],
    }
    for name in ("M", "C1", "K0", "K2"):
        errors = [
            abs(actual[name][i][j]-expected[name][i][j])
            for i in range(2) for j in range(2)
        ]
        maximum = max(errors)
        if maximum > TOLERANCE:
            raise AssertionError(f"{name} max error {maximum:.9f} exceeds {TOLERANCE}")
        print(f"PASS {name}: max matrix-entry error {maximum:.9f}")
    print("PASS: physical-parameter mapping independently reproduced.")
    print("Claim ceiling: rounded canonical benchmark arithmetic only.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
