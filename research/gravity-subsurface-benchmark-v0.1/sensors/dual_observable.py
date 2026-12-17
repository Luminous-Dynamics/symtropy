"""Synthetic ambiguity demo for co-located gravity and vertical-gradient sensing.

Two different homogeneous prisms are density-scaled to produce the same
down-positive gravity at one station. A finite vertical baseline measures
d(g_down)/d(elevation_up), in Eotvos. This is a mathematical demonstration,
not a quantum sensor or field-performance benchmark.
"""
from __future__ import annotations
import json
from pathlib import Path

from test_prism_parity import prism_exact

SHALLOW = (-100., 100., -100., 100., -350., -80., 600.)
DEEP_UNSCALED = (-200., 200., -200., 200., -800., -400., 1000.)


def gravity_down(prism, easting_m=0., northing_m=0., elevation_m_up=0.):
    return float(prism_exact(prism, (easting_m, northing_m, elevation_m_up))[2])


def vertical_gradient_eotvos(prism, baseline_m, easting_m=0., northing_m=0.,
                             midpoint_elevation_m_up=0.):
    """Return d(g_down)/d(elevation_up), using a centred vertical baseline.

    1 mGal/m = 10^-5 s^-2 = 10^4 Eotvos. Sign convention is explicit.
    """
    if not (baseline_m > 0.):
        raise ValueError("baseline must be finite and positive")
    h = baseline_m / 2.
    upper = gravity_down(prism, easting_m, northing_m, midpoint_elevation_m_up+h)
    lower = gravity_down(prism, easting_m, northing_m, midpoint_elevation_m_up-h)
    return (upper-lower)/baseline_m*1.0e4


def rescale_density_to_match_reference(prism, target_g_mgal, point=(0., 0., 0.)):
    base = gravity_down(prism, *point)
    if base == 0.:
        raise ValueError("cannot match a zero gravity reference")
    return tuple(prism[:-1]) + (prism[-1]*target_g_mgal/base,)


def run():
    target = gravity_down(SHALLOW)
    deep = rescale_density_to_match_reference(DEEP_UNSCALED, target)
    sweep = []
    for baseline in (0.25, 0.5, 1., 2., 5.):
        a = vertical_gradient_eotvos(SHALLOW, baseline)
        b = vertical_gradient_eotvos(deep, baseline)
        sweep.append({"baseline_m":baseline, "shallow_gradient_eotvos":a,
                      "deep_gradient_eotvos":b, "separation_eotvos":abs(a-b)})
    profile = []
    for x in (-500., -300., -150., 0., 150., 300., 500.):
        a, b = gravity_down(SHALLOW, x), gravity_down(deep, x)
        profile.append({"easting_m":x, "shallow_gdown_mgal":a,
                        "deep_gdown_mgal":b, "difference_mgal":b-a})
    separation = abs(vertical_gradient_eotvos(SHALLOW, 1.)-
                     vertical_gradient_eotvos(deep, 1.))
    result = {
        "classification":"synthetic two-prism single-station ambiguity demonstration; not instrument or field qualification",
        "convention":{"gravity":"down-positive mGal","gradient":"d(g_down)/d(elevation_up), Eotvos",
                      "conversion":"1 mGal/m = 10000 Eotvos"},
        "shallow":{"bounds_m":list(SHALLOW[:6]),"density_contrast_kg_m3":SHALLOW[-1]},
        "deep":{"bounds_m":list(deep[:6]),"density_contrast_kg_m3":deep[-1]},
        "reference_station":{"easting_m":0.,"northing_m":0.,"elevation_m_up":0.,
            "shallow_gdown_mgal":gravity_down(SHALLOW),"deep_gdown_mgal":gravity_down(deep),
            "absolute_difference_mgal":abs(gravity_down(SHALLOW)-gravity_down(deep))},
        "gradient_baseline_sweep":sweep,"one_metre_gradient_separation_eotvos":separation,
        "hypothetical_noise_sensitivity":[{"assumed_sigma_eotvos":s,
            "separation_sigma":separation/s,"note":"scenario arithmetic only; not an instrument specification"}
            for s in (0.1,0.5,1.,2.,5.,10.)],
        "gravity_profile":profile,
        "claim_boundary":[
            "The two models are constructed to match gravity at one reference station by density scaling.",
            "A vertical gradient at that station separates these two selected models in this synthetic case.",
            "A multi-station gravity survey may also distinguish the hypotheses; gradient is complementary, not a universal substitute.",
            "No atomic gravimeter, spring gravimeter, robot, GPR, measured calibration history or field geology is used."
        ]}
    return result


def main():
    root=Path(__file__).resolve().parents[1]
    out=root/"results"/"DUAL_OBSERVABLE_AMBIGUITY_V0_1.json"
    out.write_text(json.dumps(run(),indent=2)+"\n",encoding="utf-8")
    print(json.dumps({"result":str(out),"gradient_separation_eotvos":run()["one_metre_gradient_separation_eotvos"}))


if __name__=="__main__":
    main()
