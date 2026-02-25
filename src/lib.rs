//! schema-validate — JSON Schema validation (draft 2020-12/07/04) with structured errors.
#[cfg(target_arch = "wasm32")]
mod wasm;

use jsonschema::JSONSchema;
use kami_guest::kami_tool;
use serde::Deserialize;
use serde_json::{json, Value};

kami_tool! {
    name: "dev.kami.schema-validate",
    version: "0.1.0",
    description: "Validate a JSON document against a JSON Schema. Returns structured errors with path.",
    handler: handle,
}

const MAX_DOC_BYTES: usize = 1_048_576;

#[derive(Deserialize)]
struct Input {
    document: Value,
    schema: Value,
}

fn handle(input: &str) -> Result<String, String> {
    let args: Input = kami_guest::parse_input(input)?;
    check_size(&args.document)?;
    let compiled = JSONSchema::compile(&args.schema).map_err(|e| format!("invalid schema: {e}"))?;
    let out = match compiled.validate(&args.document) {
        Ok(()) => json!({
            "valid": true,
            "errors": [],
            "error_count": 0,
        }),
        Err(errors) => {
            let errs: Vec<Value> = errors
                .map(|e| {
                    json!({
                        "path": e.instance_path.to_string(),
                        "message": e.to_string(),
                        "schema_path": e.schema_path.to_string(),
                    })
                })
                .collect();
            let count = errs.len();
            json!({
                "valid": false,
                "errors": errs,
                "error_count": count,
            })
        }
    };
    kami_guest::to_output(&out)
}

fn check_size(doc: &Value) -> Result<(), String> {
    let s = serde_json::to_string(doc).map_err(|e| format!("cannot serialize document: {e}"))?;
    if s.len() > MAX_DOC_BYTES {
        return Err("document too large (max 1 MB)".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
