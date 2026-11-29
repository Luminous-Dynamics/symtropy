use orbital_assurance_bundle_bench::dependency_adequacy::{AdequacyCorpus, evaluate};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::env;
use std::error::Error;
use std::fs;

const RECEIPT_SCHEMA: &str = "luminous.orbital-dependency-adequacy.receipt.v0.1";

#[derive(Serialize)]
struct Receipt {
    receipt_schema: &'static str,
    source_commit: String,
    fixture_sha256: String,
    result: String,
    evaluation: orbital_assurance_bundle_bench::dependency_adequacy::AdequacyEvaluation,
    authority_granted: bool,
}

fn valid_commit(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let fixture_path = args.next().ok_or("usage: dependency-graph-adequacy <corpus.json> --source-commit <40-hex>")?;
    let flag = args.next().ok_or("missing --source-commit")?;
    let source_commit = args.next().ok_or("missing source commit")?;
    if flag != "--source-commit" || !valid_commit(&source_commit) {
        return Err("invalid --source-commit arguments".into());
    }

    let source = fs::read_to_string(&fixture_path)?;
    let corpus: AdequacyCorpus = serde_json::from_str(&source)?;
    let evaluation = evaluate(&corpus)?;
    let fixture_sha256 = format!("{:x}", Sha256::digest(source.as_bytes()));
    let result = evaluation.result.clone();
    let receipt = Receipt {
        receipt_schema: RECEIPT_SCHEMA,
        source_commit,
        fixture_sha256,
        result,
        authority_granted: false,
        evaluation,
    };
    println!("{}", serde_json::to_string_pretty(&receipt)?);
    if receipt.result != "pass" || receipt.authority_granted {
        std::process::exit(1);
    }
    Ok(())
}
