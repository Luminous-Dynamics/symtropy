#!/usr/bin/env python3
"""Meta-validate ancestry schemas and validate the frozen corpus/receipt."""
from __future__ import annotations
import json, subprocess, sys, tempfile
from pathlib import Path
import jsonschema

ROOT=Path(__file__).resolve().parents[1]
CORPUS_SCHEMA=ROOT/"schema/v0.1/corpus.schema.json"
RECEIPT_SCHEMA=ROOT/"schema/v0.1/receipt.schema.json"
CORPUS=ROOT/"fixtures/v0.1/cases.json"

def main():
    cs=json.loads(CORPUS_SCHEMA.read_text(encoding="utf-8"))
    rs=json.loads(RECEIPT_SCHEMA.read_text(encoding="utf-8"))
    jsonschema.Draft202012Validator.check_schema(cs)
    jsonschema.Draft202012Validator.check_schema(rs)
    corpus=json.loads(CORPUS.read_text(encoding="utf-8"))
    jsonschema.Draft202012Validator(cs).validate(corpus)
    with tempfile.TemporaryDirectory() as tmp:
        receipt_path=Path(tmp)/"receipt.json"
        subprocess.run([sys.executable,str(ROOT/"scripts/validate_corpus.py"),str(CORPUS),
                        "--source-commit","0"*40,"--evaluation-split","test",
                        "--receipt-out",str(receipt_path)],check=True,capture_output=True,text=True)
        receipt=json.loads(receipt_path.read_text(encoding="utf-8"))
        jsonschema.Draft202012Validator(rs).validate(receipt)
    print("PASS: corpus schema meta-validation and frozen corpus")
    print("PASS: receipt schema meta-validation and generated receipt")
    print("CLAIM CEILING: synthetic-event-ancestry-contract-only")
    return 0

if __name__=="__main__":
    raise SystemExit(main())
