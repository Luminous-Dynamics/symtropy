#!/usr/bin/env python3
"""NEREID R1.3 contract/data validator; stdlib only, not a naval solver."""
import argparse, json, math, re, sys
from pathlib import Path

HEX64 = re.compile(r"^[0-9a-f]{64}$")

class Invalid(ValueError): pass

def num(v, name, minimum=None, strict=False):
    if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v):
        raise Invalid(f"{name}: finite number required")
    if minimum is not None and (v <= minimum if strict else v < minimum):
        raise Invalid(f"{name}: lower bound violated")
    return float(v)

def integer(v, name, minimum=0):
    if isinstance(v, bool) or not isinstance(v, int) or v < minimum:
        raise Invalid(f"{name}: integer >= {minimum} required")
    return v

def text(v, name):
    if not isinstance(v, str) or not v.strip():
        raise Invalid(f"{name}: non-empty string required")
    return v

def validate_contract(c, allow_synthetic=False):
    required = ("contract_id","revision","branch","status","passengers","crew",
                "design_life_years","route_ensemble_ref","regulatory_basis_ref","missions","requirements_digest")
    missing = [k for k in required if c.get(k) is None]
    if missing: raise Invalid("unresolved: " + ", ".join(missing))
    text(c["contract_id"], "contract_id")
    integer(c["revision"], "revision", 1)
    if c["status"] != "frozen": raise Invalid("contract must be frozen")
    branch = c["branch"]
    if branch not in ("mode_a_yacht","mode_b_passenger_ship","expedition_science"):
        raise Invalid("unknown design branch")
    pax = integer(c["passengers"], "passengers")
    crew = integer(c["crew"], "crew", 1)
    num(c["design_life_years"], "design_life_years", 0, True)
    if branch == "mode_a_yacht" and not 1 <= pax <= 36:
        raise Invalid("Mode A passenger count must be 1..36")
    if branch == "mode_b_passenger_ship" and pax <= 12:
        raise Invalid("Mode B passenger count must exceed 12")
    if not HEX64.fullmatch(str(c["requirements_digest"])):
        raise Invalid("requirements_digest must be lowercase SHA-256 hex")
    text(c["route_ensemble_ref"], "route_ensemble_ref")
    text(c["regulatory_basis_ref"], "regulatory_basis_ref")
    for k in ("design_speed_kn","cruise_speed_kn","range_nm","endurance_days",
              "max_draft_m","max_air_draft_m","max_loa_m","max_beam_m"):
        num(c.get(k), k, 0, True)
    if not isinstance(c["missions"], list) or not c["missions"]:
        raise Invalid("at least one mission required")
    seen = set()
    for m in c["missions"]:
        mid = text(m.get("mission_id"), "mission_id")
        if mid in seen: raise Invalid("duplicate mission_id")
        seen.add(mid)
        text(m.get("service_level"), "service_level")
        if not isinstance(m.get("mandatory"), bool): raise Invalid("mandatory must be boolean")
        text(m.get("route_distribution_ref"), "route_distribution_ref")
    if c.get("synthetic", False) and not allow_synthetic:
        raise Invalid("synthetic contract cannot be production design basis")
    return {"status":"PASS","branch":branch,"passengers":pax,"crew":crew,
            "total_persons":pax+crew,"synthetic":bool(c.get("synthetic",False))}

def close_mass_ledger(m):
    if m.get("completeness") != "COMPLETE": raise Invalid("mass ledger not COMPLETE")
    items = m.get("items")
    if not isinstance(items, list) or not items: raise Invalid("mass items required")
    ids=set(); mass=mx=my=mz=unc=0.0
    for item in items:
        i=text(item.get("item_id"),"item_id")
        if i in ids: raise Invalid("duplicate mass item")
        ids.add(i)
        w=num(item.get("mass_kg"),"mass_kg",0)
        p=[num(item.get(k),k) for k in ("x_m","y_m","z_m")]
        s=num(item.get("mass_sigma_kg"),"mass_sigma_kg",0)
        mass+=w; mx+=w*p[0]; my+=w*p[1]; mz+=w*p[2]; unc+=s
    if mass <= 0: raise Invalid("total mass must be positive")
    return {"mass_kg":mass,"cg_m":[mx/mass,my/mass,mz/mass],
            "conservative_mass_uncertainty_kg":unc}

def validate_energy(e):
    src=e.get("external_sources_kwh"); loads=e.get("loads_kwh")
    if not isinstance(src,dict) or not isinstance(loads,dict):
        raise Invalid("external_sources_kwh and loads_kwh required")
    forbidden={"avoided_propulsion_kwh","battery_discharge_kwh","battery_charge_kwh"}
    if forbidden.intersection(src) or forbidden.intersection(loads):
        raise Invalid("battery flows and avoided propulsion must remain separate accounting categories")
    external=sum(num(v,"external source",0) for v in src.values())
    demand=sum(num(v,"load",0) for v in loads.values())
    discharge=num(e.get("battery_discharge_kwh"),"battery discharge",0)
    charge=num(e.get("battery_charge_kwh"),"battery charge",0)
    loss=num(e.get("conversion_losses_kwh"),"conversion losses",0)
    export=num(e.get("export_kwh",0),"export",0)
    tol=num(e.get("residual_tolerance_kwh"),"residual tolerance",0,True)
    residual=external+discharge-demand-charge-loss-export
    if abs(residual)>tol: raise Invalid(f"energy imbalance: residual={residual} kWh")
    return {"external_supply_kwh":external,"battery_discharge_kwh":discharge,
            "loads_kwh":demand,"battery_charge_kwh":charge,
            "losses_kwh":loss,"export_kwh":export,"residual_kwh":residual}

def compare(a,b):
    digest=a.get("service_contract_digest")
    if not isinstance(digest,str) or not HEX64.fullmatch(digest) or digest != b.get("service_contract_digest"):
        raise Invalid("candidate comparison requires identical valid SHA-256 service_contract_digest")
    if a.get("eligibility") != "PASS" or b.get("eligibility") != "PASS":
        raise Invalid("both candidates require eligibility=PASS")
    oa,ob=a.get("objectives",{}),b.get("objectives",{})
    if not oa or set(oa)!=set(ob): raise Invalid("objective sets differ or empty")
    an=bn=True; ast=bst=False
    for key in sorted(oa):
        x,y=oa[key],ob[key]
        if x.get("unit")!=y.get("unit") or x.get("direction")!=y.get("direction"):
            raise Invalid(f"{key}: incompatible unit/direction")
        xl=num(x.get("lower"),key+".lower"); xu=num(x.get("upper"),key+".upper")
        yl=num(y.get("lower"),key+".lower"); yu=num(y.get("upper"),key+".upper")
        if xl>xu or yl>yu: raise Invalid(f"{key}: invalid interval")
        if x["direction"]=="MINIMIZE":
            an &= xu<=yl; bn &= yu<=xl; ast |= xu<yl; bst |= yu<xl
        elif x["direction"]=="MAXIMIZE":
            an &= xl>=yu; bn &= yl>=xu; ast |= xl>yu; bst |= yl>xu
        else: raise Invalid(f"{key}: invalid direction")
    result=("A_ROBUSTLY_DOMINATES_B" if an and ast else
            "B_ROBUSTLY_DOMINATES_A" if bn and bst else "INCOMPARABLE")
    return {"result":result,"selection_authorized":False,
            "reason":"screening result only; physical and authority gates remain separate"}

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("input",type=Path)
    ap.add_argument("--synthetic",action="store_true")
    ap.add_argument("--compare",action="store_true")
    a=ap.parse_args()
    try:
        d=json.loads(a.input.read_text())
        out=compare(d["candidate_a"],d["candidate_b"]) if a.compare else validate_contract(d,a.synthetic)
        print(json.dumps(out,indent=2,sort_keys=True)); return 0
    except (OSError,ValueError,KeyError) as exc:
        print(f"FAIL: {exc}",file=sys.stderr); return 2
if __name__=="__main__": raise SystemExit(main())
