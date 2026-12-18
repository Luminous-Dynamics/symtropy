#!/usr/bin/env python3
"""Dependency-free fail-closed checks for NEREID AETHER ledger semantics."""
import argparse, json
from pathlib import Path

NONNEGATIVE = ("pv_module_kwh", "pv_bus_kwh", "wind_aux_kwh",
               "battery_charge_kwh", "battery_discharge_kwh", "hotel_kwh",
               "propulsion_input_kwh", "unserved_kwh")

def validate(case):
    errors=[]
    if case.get("status") == "SYNTHETIC":
        pass
    ledger=case.get("ledger", {})
    for key in NONNEGATIVE:
        value=ledger.get(key)
        if not isinstance(value,(int,float)) or value < 0:
            errors.append(f"{key}: missing, nonnumeric or negative")
    module=ledger.get("pv_module_kwh",0)
    bus=ledger.get("pv_bus_kwh",0)
    if bus > module + 1e-9:
        errors.append("pv_bus_kwh exceeds pv_module_kwh without declared external contribution")
    if not case.get("service_contract_digest"):
        errors.append("missing service contract digest")
    if case.get("candidate_id") == case.get("baseline_id"):
        errors.append("candidate and baseline identities must differ")
    if not case.get("route_window_id"):
        errors.append("missing paired route-window identity")
    for i,item in enumerate(case.get("evidence", [])):
        if not item.get("artifact_digest") or not item.get("method"):
            errors.append(f"evidence[{i}] missing digest or method")
        u=item.get("uncertainty")
        if not isinstance(u,(int,float)) or u < 0:
            errors.append(f"evidence[{i}] missing valid uncertainty")
    if "wind_net_shaft_kwh_avoided" not in ledger:
        errors.append("missing net wind propulsion ledger; gross thrust is not a saving")
    return errors

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("case",type=Path)
    ap.add_argument("--allow-synthetic",action="store_true")
    args=ap.parse_args()
    case=json.loads(args.case.read_text())
    if case.get("status")=="SYNTHETIC" and not args.allow_synthetic:
        raise SystemExit("REJECT: synthetic case requires explicit --allow-synthetic")
    errors=validate(case)
    if errors:
        print("FAIL")
        for e in errors: print("-",e)
        raise SystemExit(1)
    print("PASS: ledger contract checks only; no physics or performance claim")
if __name__=="__main__": main()
