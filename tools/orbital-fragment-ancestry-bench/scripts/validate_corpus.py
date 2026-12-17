#!/usr/bin/env python3
"""Standard-library validator/evaluator for the synthetic open-world ancestry corpus."""
from __future__ import annotations
import argparse, hashlib, json, math, re, sys
from collections import Counter
from pathlib import Path

UNKNOWN="UNKNOWN-SOURCE"
SPLITS=("train","calibration","test")
DISPOSITIONS={"high_confidence_parent","unknown_source","unresolved","out_of_domain","insufficient_evidence"}
HEX64=re.compile(r"^[0-9a-f]{64}$")
HEX40=re.compile(r"^[0-9a-f]{40}$")
PARENT_THRESHOLD=0.90
UNKNOWN_THRESHOLD=0.95
MEMBER_THRESHOLD=0.50
SUM_TOL=1e-9
LOG_FLOOR=1e-15

class CorpusError(ValueError):
    pass

def finite_number(x):
    return isinstance(x,(int,float)) and not isinstance(x,bool) and math.isfinite(x)

def digest(x):
    return isinstance(x,str) and HEX64.fullmatch(x) is not None

def sum_one(rows, path, errors):
    if not isinstance(rows,list) or any(not isinstance(x,dict) for x in rows):
        errors.append(f"{path}: rows must be objects")
        return
    vals=[x.get("probability") for x in rows]
    if any(not finite_number(x) or x<0 or x>1 for x in vals):
        errors.append(f"{path}: probabilities must be finite and in [0,1]")
    elif abs(sum(vals)-1.0)>SUM_TOL:
        errors.append(f"{path}: categorical probabilities do not sum to one")

def validate(corpus):
    e=[]
    if not isinstance(corpus,dict): return ["corpus root must be an object"]
    if corpus.get("schema")!="luminous.orbital-fragment-ancestry.corpus.v0.1": e.append("wrong corpus schema")
    if corpus.get("evidence_class")!="synthetic": e.append("v0.1 corpus must be marked synthetic")
    if corpus.get("claim_ceiling")!="synthetic-event-ancestry-contract-only": e.append("claim ceiling missing or changed")
    universe=corpus.get("parent_candidate_universe")
    if not isinstance(universe,list) or len(universe)<2 or any(not isinstance(x,str) or not x for x in universe):
        e.append("candidate universe must contain at least two IDs"); universe=[]
    if len(set(universe))!=len(universe): e.append("candidate universe contains duplicate IDs")
    if universe.count(UNKNOWN)!=1: e.append("candidate universe must contain exactly one UNKNOWN-SOURCE")
    candidates=set(universe)
    cases=corpus.get("cases")
    if not isinstance(cases,list) or not cases: return e+["cases must be a non-empty array"]
    if corpus.get("parent_family_holdout") not in (True,False): e.append("parent_family_holdout must be boolean")
    case_ids=set(); event_ids=set(); evidence_global=set(); family_split={}
    split_counts=Counter()
    for i,c in enumerate(cases):
        p=f"cases[{i}]"
        if not isinstance(c,dict): e.append(f"{p}: case must be object"); continue
        cid=c.get("case_id"); event=c.get("event_family_id"); split=c.get("split")
        if not isinstance(cid,str) or not cid: e.append(f"{p}: missing case_id")
        elif cid in case_ids: e.append(f"{p}: duplicate case_id {cid}")
        else: case_ids.add(cid)
        if not isinstance(event,str) or not event: e.append(f"{p}: missing event_family_id")
        elif event in event_ids: e.append(f"{p}: event split across rows; aggregate to one case per event")
        else: event_ids.add(event)
        if split not in SPLITS: e.append(f"{p}: invalid split {split!r}")
        else: split_counts[split]+=1
        family=c.get("parent_family_id")
        if family is not None and (not isinstance(family,str) or not family): e.append(f"{p}: invalid parent_family_id")
        if corpus.get("parent_family_holdout") is True and isinstance(family,str) and split in SPLITS:
            old=family_split.setdefault(family,split)
            if old!=split: e.append(f"{p}: parent-family leakage across {old}/{split}")
        cutoff=c.get("evidence_cutoff_utc_ms")
        if not isinstance(cutoff,int) or isinstance(cutoff,bool) or cutoff<0:
            e.append(f"{p}: invalid evidence cutoff"); cutoff=-1
        local=set()
        obs=c.get("observations")
        if not isinstance(obs,list) or not obs: e.append(f"{p}: observations required"); obs=[]
        for j,x in enumerate(obs):
            q=f"{p}.observations[{j}]"
            if not isinstance(x,dict): e.append(f"{q}: expected object"); continue
            oid=x.get("observation_id")
            if not isinstance(oid,str) or not oid: e.append(f"{q}: observation ID missing")
            elif oid in evidence_global: e.append(f"{q}: duplicate evidence ID {oid}")
            else: local.add(oid); evidence_global.add(oid)
            if not isinstance(x.get("sensor_id"),str) or not x["sensor_id"]: e.append(f"{q}: sensor ID missing")
            if x.get("kind") not in {"radar_tracklet","optical_tracklet","catalogue_record","published_event_report"}: e.append(f"{q}: invalid observation kind")
            t=x.get("time_utc_ms")
            if not isinstance(t,int) or isinstance(t,bool) or t<0: e.append(f"{q}: invalid observation time")
            elif cutoff>=0 and t>cutoff: e.append(f"{q}: observation after as-of evidence cutoff")
            if not digest(x.get("source_digest")): e.append(f"{q}: invalid source SHA-256")
        products=c.get("orbit_products")
        if not isinstance(products,list): e.append(f"{p}: orbit_products must be array"); products=[]
        for j,x in enumerate(products):
            q=f"{p}.orbit_products[{j}]"
            if not isinstance(x,dict): e.append(f"{q}: expected object"); continue
            pid=x.get("product_id")
            if not isinstance(pid,str) or not pid: e.append(f"{q}: product ID missing")
            elif pid in evidence_global: e.append(f"{q}: duplicate evidence ID {pid}")
            else: local.add(pid); evidence_global.add(pid)
            if x.get("format") not in {"OMM_GP","CDM","DEFINITIVE_OD","SYNTHETIC_STATE"}: e.append(f"{q}: unsupported orbit format")
            if not isinstance(x.get("state_semantics"),str) or not x["state_semantics"]: e.append(f"{q}: state semantics missing")
            if x.get("covariance_semantics") not in {"NOT_SUPPLIED","SUPPLIED_WITH_SEPARATE_EVIDENCE","UNKNOWN"}: e.append(f"{q}: covariance semantics invalid")
            if x.get("format")=="OMM_GP" and x.get("state_semantics")!="SGP4_GP_MEAN_ELEMENTS": e.append(f"{q}: OMM_GP cannot be promoted to precision OD")
            if x.get("format")=="OMM_GP" and x.get("covariance_semantics")!="NOT_SUPPLIED": e.append(f"{q}: OMM_GP cannot imply unsupplied covariance")
            if not digest(x.get("source_digest")): e.append(f"{q}: invalid source SHA-256")
        truth=c.get("truth")
        if not isinstance(truth,dict): e.append(f"{p}: truth missing"); truth={}
        parent_truth=truth.get("parent_class")
        if not isinstance(parent_truth,str) or parent_truth not in candidates: e.append(f"{p}: truth parent outside candidate universe")
        mechanism_truth=truth.get("mechanism")
        if not isinstance(mechanism_truth,str) or not mechanism_truth: e.append(f"{p}: truth mechanism missing")
        epoch=truth.get("event_epoch_utc_ms")
        if not isinstance(epoch,int) or isinstance(epoch,bool) or epoch<0: e.append(f"{p}: invalid truth event epoch")
        true_members=truth.get("member_object_ids")
        if not isinstance(true_members,list) or any(not isinstance(x,str) or not x for x in true_members): e.append(f"{p}: invalid truth member IDs")
        elif len(set(true_members))!=len(true_members): e.append(f"{p}: duplicate truth member ID")
        b=c.get("hypothesis_bundle")
        if not isinstance(b,dict): e.append(f"{p}: hypothesis_bundle missing"); b={}
        if not isinstance(b.get("hypothesis_id"),str) or not b["hypothesis_id"]: e.append(f"{p}: hypothesis ID missing")
        disposition=b.get("disposition")
        if not isinstance(disposition,str) or disposition not in DISPOSITIONS: e.append(f"{p}: invalid disposition")
        parent_rows=b.get("parent_hypotheses")
        parent_map={}
        if not isinstance(parent_rows,list) or len(parent_rows)<2: e.append(f"{p}: at least two parent hypotheses required"); parent_rows=[]
        for j,x in enumerate(parent_rows):
            q=f"{p}.parent_hypotheses[{j}]"
            if not isinstance(x,dict): e.append(f"{q}: expected object"); continue
            candidate=x.get("parent_candidate_id"); probability=x.get("probability")
            if not isinstance(candidate,str) or candidate not in candidates: e.append(f"{q}: candidate outside frozen universe")
            elif candidate in parent_map: e.append(f"{q}: duplicate parent candidate")
            elif finite_number(probability) and 0<=probability<=1: parent_map[candidate]=float(probability)
            else: e.append(f"{q}: probability invalid")
            refs=x.get("evidence_refs")
            if not isinstance(refs,list) or not refs or any(not isinstance(r,str) or r not in local for r in refs): e.append(f"{q}: unresolved evidence reference")
            elif len(refs)!=len(set(refs)): e.append(f"{q}: duplicate evidence reference")
        if UNKNOWN not in parent_map: e.append(f"{p}: UNKNOWN-SOURCE posterior alternative required")
        sum_one(parent_rows,f"{p}.parent_hypotheses",e)
        mechanism_rows=b.get("mechanism_hypotheses")
        mechanisms={}
        if not isinstance(mechanism_rows,list) or len(mechanism_rows)<2: e.append(f"{p}: at least two mechanism hypotheses required"); mechanism_rows=[]
        for j,x in enumerate(mechanism_rows):
            q=f"{p}.mechanism_hypotheses[{j}]"
            if not isinstance(x,dict): e.append(f"{q}: expected object"); continue
            name=x.get("mechanism"); v=x.get("probability")
            if not isinstance(name,str) or not name: e.append(f"{q}: mechanism missing")
            elif name in mechanisms: e.append(f"{q}: duplicate mechanism")
            elif finite_number(v) and 0<=v<=1: mechanisms[name]=float(v)
            else: e.append(f"{q}: probability invalid")
        if "unknown" not in mechanisms: e.append(f"{p}: unknown mechanism alternative required")
        if isinstance(mechanism_truth,str) and mechanism_truth not in mechanisms: e.append(f"{p}: truth mechanism absent from alternatives")
        sum_one(mechanism_rows,f"{p}.mechanism_hypotheses",e)
        support=b.get("event_time_support")
        if not isinstance(support,dict): e.append(f"{p}: event-time support missing")
        else:
            lo,hi,level=support.get("lower_utc_ms"),support.get("upper_utc_ms"),support.get("coverage_level")
            if not isinstance(lo,int) or isinstance(lo,bool) or not isinstance(hi,int) or isinstance(hi,bool) or lo<0 or hi<lo: e.append(f"{p}: invalid event-time interval")
            if not finite_number(level) or not 0<level<1: e.append(f"{p}: invalid nominal event-time coverage")
        members=b.get("member_hypotheses")
        if not isinstance(members,list): e.append(f"{p}: member hypotheses must be array"); members=[]
        member_ids=set()
        for j,x in enumerate(members):
            q=f"{p}.member_hypotheses[{j}]"
            if not isinstance(x,dict): e.append(f"{q}: expected object"); continue
            oid=x.get("object_hypothesis_id"); v=x.get("probability"); refs=x.get("evidence_refs")
            if not isinstance(oid,str) or not oid: e.append(f"{q}: member hypothesis ID missing")
            elif oid in member_ids: e.append(f"{q}: duplicate member hypothesis")
            else: member_ids.add(oid)
            if not finite_number(v) or not 0<=v<=1: e.append(f"{q}: member marginal probability invalid")
            if not isinstance(refs,list) or not refs or any(not isinstance(r,str) or r not in local for r in refs): e.append(f"{q}: unresolved evidence reference")
        # Member values are Bernoulli marginals; they intentionally do not sum to one.
        if disposition=="high_confidence_parent" and parent_map:
            known={k:v for k,v in parent_map.items() if k!=UNKNOWN}
            top=max(known,key=known.get,default=None)
            other=max((v for k,v in parent_map.items() if k!=top),default=-1.0)
            if top is None or parent_map[top]<PARENT_THRESHOLD or parent_map[top]<=other: e.append(f"{p}: high-confidence parent requires a unique top class >= threshold")
        if disposition=="unknown_source" and parent_map:
            unknown_p=parent_map.get(UNKNOWN,0.0)
            known_top=max((v for k,v in parent_map.items() if k!=UNKNOWN),default=-1.0)
            if unknown_p<UNKNOWN_THRESHOLD or unknown_p<=known_top: e.append(f"{p}: unknown-source disposition requires unique UNKNOWN-SOURCE top class >= threshold")
        flags=c.get("authority_flags")
        expected={"legal_identity_established":False,"ownership_determined":False,"mission_authorized":False,"physical_qualification_granted":False}
        if flags!=expected: e.append(f"{p}: ancestry cannot assert identity, ownership, authority or physical qualification")
    for split in SPLITS:
        if split_counts[split]==0: e.append(f"empty split: {split}")
    if corpus.get("parent_family_holdout") is True:
        # Parent-family holdout is optional. If true, every non-null family must
        # occur in only one split (checked inline above by a second pass).
        seen={}
        for c in cases:
            if isinstance(c,dict) and isinstance(c.get("parent_family_id"),str):
                f=c["parent_family_id"]; old=seen.setdefault(f,c.get("split"))
                if old!=c.get("split"): e.append(f"parent-family leakage: {f}")
    return e

def wilson(k,n):
    if n==0: return None
    z=1.959963984540054; p=k/n; d=1+z*z/n
    c=(p+z*z/(2*n))/d; h=z*math.sqrt(p*(1-p)/n+z*z/(4*n*n))/d
    return [max(0,c-h),min(1,c+h)]

def score(corpus, split="test"):
    cases=[x for x in corpus["cases"] if x["split"]==split]
    if not cases: raise CorpusError("evaluation split is empty")
    universe=corpus["parent_candidate_universe"]
    brier=[]; losses=[]; top_rows=[]; mech=0; covered=0; widths=[]
    unknown_truth=unknown_pred=unknown_tp=0
    accepted=correct=0; member_tp=member_fp=member_fn=0; per_case=[]
    for c in cases:
        truth=c["truth"]; b=c["hypothesis_bundle"]
        pm={x["parent_candidate_id"]:float(x["probability"]) for x in b["parent_hypotheses"]}
        p={x:pm.get(x,0.0) for x in universe}
        brier.append(sum((p[x]-(x==truth["parent_class"]))**2 for x in universe))
        losses.append(-math.log(max(p[truth["parent_class"]],LOG_FLOOR)))
        top=max(universe,key=lambda x:(p[x],x)); top_rows.append((p[top],top==truth["parent_class"]))
        mm={x["mechanism"]:x["probability"] for x in b["mechanism_hypotheses"]}
        mech+=int(max(mm,key=lambda x:(mm[x],x))==truth["mechanism"])
        t=b["event_time_support"]; hit=t["lower_utc_ms"]<=truth["event_epoch_utc_ms"]<=t["upper_utc_ms"]
        covered+=int(hit); widths.append(t["upper_utc_ms"]-t["lower_utc_ms"])
        unknown_truth+=int(truth["parent_class"]==UNKNOWN)
        unknown_pred+=int(b["disposition"]=="unknown_source")
        unknown_tp+=int(truth["parent_class"]==UNKNOWN and b["disposition"]=="unknown_source")
        if b["disposition"]=="high_confidence_parent":
            accepted+=1; correct+=int(top==truth["parent_class"] and top!=UNKNOWN)
        pred={x["object_hypothesis_id"] for x in b["member_hypotheses"] if x["probability"]>=MEMBER_THRESHOLD}
        true=set(truth["member_object_ids"])
        member_tp+=len(pred&true); member_fp+=len(pred-true); member_fn+=len(true-pred)
        per_case.append((c["case_id"],truth["parent_class"],top,b["disposition"],hit))
    ece=0.0
    for i in range(10):
        bucket=[x for x in top_rows if min(9,int(x[0]*10))==i]
        if bucket:
            ece+=len(bucket)/len(top_rows)*abs(sum(x[0] for x in bucket)/len(bucket)-sum(float(x[1]) for x in bucket)/len(bucket))
    curve=[]
    for threshold in (0.50,0.70,0.80,0.90,0.95,0.99):
        ok=[]
        for c in cases:
            pp={x["parent_candidate_id"]:x["probability"] for x in c["hypothesis_bundle"]["parent_hypotheses"]}
            known=max((x for x in universe if x!=UNKNOWN),key=lambda x:(pp.get(x,0),x))
            if pp.get(known,0)>=threshold and pp.get(known,0)>pp.get(UNKNOWN,0):
                ok.append(known==c["truth"]["parent_class"])
        curve.append({"threshold":threshold,"claims":len(ok),"coverage":len(ok)/len(cases),
                      "precision":sum(ok)/len(ok) if ok else None,
                      "selective_risk":1-sum(ok)/len(ok) if ok else None})
    split_counts=dict(Counter(x["split"] for x in corpus["cases"]))
    return {"case_count":len(cases),"split_counts":split_counts,
            "high_confidence_parent_claims":accepted,"high_confidence_parent_precision":correct/accepted if accepted else None,
            "unknown_source_truth_cases":unknown_truth,"unknown_source_predicted_cases":unknown_pred,
            "unknown_source_precision":unknown_tp/unknown_pred if unknown_pred else None,
            "unknown_source_recall":unknown_tp/unknown_truth if unknown_truth else None,
            "parent_brier_score_macro":sum(brier)/len(brier),"parent_log_loss":sum(losses)/len(losses),
            "mechanism_top_accuracy":mech/len(cases),"event_time_interval_coverage":covered/len(cases),
            "mean_event_time_interval_width_ms":sum(widths)/len(widths),
            "member_precision_at_0_5":member_tp/(member_tp+member_fp) if member_tp+member_fp else None,
            "member_recall_at_0_5":member_tp/(member_tp+member_fn) if member_tp+member_fn else None,
            "parent_coverage_risk_curve":curve,"per_case":[{"case_id":a,"truth_parent":b,"top_parent":c,"disposition":d,"time_covered":e} for a,b,c,d,e in per_case],
            "claim_ceiling":"synthetic-event-ancestry-contract-only","physical_qualification_granted":False,
            "legal_identity_established":False,"ownership_determined":False,"mission_authorized":False}

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("corpus",type=Path)
    parser.add_argument("--source-commit",required=True)
    parser.add_argument("--evaluation-split",choices=SPLITS,default="test")
    parser.add_argument("--receipt-out",required=True,type=Path)
    args=parser.parse_args()
    if not HEX40.fullmatch(args.source_commit): parser.error("--source-commit must be a 40-character lowercase commit SHA")
    try:
        corpus=json.loads(args.corpus.read_text(encoding="utf-8"),parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        errors=validate(corpus)
        if errors: raise CorpusError("\n".join(errors))
        root=Path(__file__).resolve().parents[1]
        schema=root/"schema/v0.1/corpus.schema.json"
        summary=score(corpus,args.evaluation_split)
        receipt={"receipt_schema":"luminous.orbital-fragment-ancestry.receipt.v0.1","source_commit":args.source_commit,
                 "corpus_sha256":sha(args.corpus),"evaluator_sha256":sha(__file__),"schema_sha256":sha(schema),
                 "result":"pass","evidence_class":"synthetic","claim_ceiling":"synthetic-event-ancestry-contract-only",
                 "summary":summary}
        args.receipt_out.parent.mkdir(parents=True,exist_ok=True)
        args.receipt_out.write_text(json.dumps(receipt,indent=2,sort_keys=True)+"\n",encoding="utf-8")
    except (OSError,json.JSONDecodeError,ValueError) as exc:
        print(f"FAIL: {exc}",file=sys.stderr); return 1
    print(json.dumps({"status":"PASS_SYNTHETIC_CONTRACT_ONLY","source_commit":args.source_commit,
                      "case_count":summary["case_count"],"high_confidence_parent_claims":summary["high_confidence_parent_claims"],
                      "unknown_source_truth_cases":summary["unknown_source_truth_cases"],
                      "event_time_interval_coverage":summary["event_time_interval_coverage"],
                      "receipt_out":str(args.receipt_out),"claim_ceiling":receipt["claim_ceiling"]},indent=2))
    return 0

class CorpusError(ValueError): pass

if __name__=="__main__": raise SystemExit(main())
