#!/usr/bin/env python3
"""Independent standard-library verification of fixed-body and Whipple matrix composition."""
from __future__ import annotations

import csv
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PARAM_FILE = ROOT / "fixtures" / "meijaard2007-physical-parameters.csv"
BODY_FILE = ROOT / "fixtures" / "fixed-rear-frame-body-expected.csv"
TOL = 1.0e-9


def read_named_values(path: Path) -> dict[str, float]:
    with path.open(newline="", encoding="utf-8") as stream:
        return {row["name"]: float(row["value"]) for row in csv.DictReader(stream)}


def derive_canonical(p: dict[str, float]) -> dict[str, list[list[float]]]:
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
    u_a = (x_a-w-c)*co-z_a*s
    i_a_ll = m_a*u_a**2 + i_a_xx*s**2 + 2*i_a_xz*s*co + i_a_zz*co**2
    i_a_lx = -m_a*u_a*z_a + i_a_xx*s + i_a_xz*co
    i_a_lz = m_a*u_a*x_a + i_a_xz*s + i_a_zz*co
    mu = c/w*co
    s_r, s_f = i_ryy/r_r, i_fyy/r_f
    s_t = s_r+s_f
    s_a = m_a*u_a+mu*m_t*x_t

    M = [
        [i_t_xx, i_a_lx+mu*i_t_xz],
        [i_a_lx+mu*i_t_xz, i_a_ll+2*mu*i_a_lz+mu**2*i_t_zz],
    ]
    K0 = [[m_t*z_t,-s_a],[-s_a,-s_a*s]]
    K2 = [[0.0,(s_t-m_t*z_t)/w*co],[0.0,(s_a+s_f*s)/w*co]]
    d = mu*s_t+s_f*co
    C1 = [
        [0.0,d+i_t_xz/w*co-mu*m_t*z_t],
        [-d,i_a_lz/w*co+mu*(s_a+i_t_zz/w*co)],
    ]
    return {"M":M,"C1":C1,"K0":K0,"K2":K2}


def main() -> int:
    p = read_named_values(PARAM_FILE)
    with BODY_FILE.open(newline="", encoding="utf-8") as stream:
        rows = list(csv.DictReader(stream))
    if len(rows) != 2 or rows[0]["body_id"] != "base-rear-frame":
        raise AssertionError("expected exact base-rear-frame plus one fixed battery row")
    battery = {key: float(rows[1][key]) for key in ("mass_kg","com_x_m","com_z_m","ixx_kg_m2","ixz_kg_m2","izz_kg_m2")}

    m0 = p["rear_frame_mass_kg"]
    x0 = p["rear_frame_com_x_m"]
    z0 = p["rear_frame_com_z_m"]
    m1 = battery["mass_kg"]
    x1 = battery["com_x_m"]
    z1 = battery["com_z_m"]
    mt = m0+m1
    xb = (m0*x0+m1*x1)/mt
    zb = (m0*z0+m1*z1)/mt

    p["rear_frame_mass_kg"] = mt
    p["rear_frame_com_x_m"] = xb
    p["rear_frame_com_z_m"] = zb
    p["rear_frame_ixx_kg_m2"] = (
        p["rear_frame_ixx_kg_m2"] + m0*(z0-zb)**2
        + battery["ixx_kg_m2"] + m1*(z1-zb)**2
    )
    p["rear_frame_ixz_kg_m2"] = (
        p["rear_frame_ixz_kg_m2"] - m0*(x0-xb)*(z0-zb)
        + battery["ixz_kg_m2"] - m1*(x1-xb)*(z1-zb)
    )
    p["rear_frame_izz_kg_m2"] = (
        p["rear_frame_izz_kg_m2"] + m0*(x0-xb)**2
        + battery["izz_kg_m2"] + m1*(x1-xb)**2
    )

    actual = derive_canonical(p)
    expected = {
        "M": [[84.055, 2.697601856014159],[2.697601856014159,0.34823644537014886]],
        "C1": [[0.0,39.10583062305368],[-0.8504004084129133,2.3764576823604773]],
        "K0": [[-87.7,-3.438217543051882],[-3.438217543051882,-1.0619468496479922]],
        "K2": [[0.0,82.89539068849558],[0.0,3.4363915508478096]],
    }
    for name in ("M","C1","K0","K2"):
        maximum = max(abs(actual[name][i][j]-expected[name][i][j]) for i in range(2) for j in range(2))
        if not math.isfinite(maximum) or maximum > TOL:
            raise AssertionError(f"{name} max matrix-entry error {maximum:.12g} exceeds {TOL}")
        print(f"PASS {name}: max absolute entry error {maximum:.3e}")
    print("PASS: independent fixed-body-to-Whipple canonical matrix chain.")
    print("Claim ceiling: synthetic planar rigid-body model arithmetic only.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
