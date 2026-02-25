//! Unit tests for schema-validate — validation, errors, edge cases.
use super::*;
use serde_json::{json, Value};

fn call(input: &str) -> Value {
    let out = handle(input).expect("handle");
    serde_json::from_str(&out).expect("json")
}

#[test]
fn valid_document() {
    let schema = json!({
        "type": "object",
        "required": ["name", "version"],
        "properties": {"name": {"type": "string"}, "version": {"type": "integer"}}
    });
    let i = json!({"document": {"name": "KAMI", "version": 1}, "schema": schema}).to_string();
    let v = call(&i);
    assert_eq!(v["valid"], true);
    assert_eq!(v["error_count"], 0);
    assert!(v["errors"].as_array().expect("array").is_empty());
}

#[test]
fn missing_required_field() {
    let schema = json!({
        "type": "object",
        "required": ["name", "version"],
        "properties": {"name": {"type": "string"}, "version": {"type": "integer"}}
    });
    let i = json!({"document": {"name": "KAMI"}, "schema": schema}).to_string();
    let v = call(&i);
    assert_eq!(v["valid"], false);
    assert!(v["error_count"].as_u64().expect("count") > 0);
}

#[test]
fn wrong_type() {
    let schema = json!({"properties": {"version": {"type": "integer"}}});
    let i = json!({"document": {"version": "abc"}, "schema": schema}).to_string();
    let v = call(&i);
    assert_eq!(v["valid"], false);
    let msg = v["errors"][0]["message"].as_str().expect("msg");
    assert!(
        msg.contains("integer") || msg.contains("type"),
        "got: {msg}"
    );
}

#[test]
fn nested_object_validation() {
    let schema = json!({
        "type": "object",
        "properties": {"user": {"type": "object", "required": ["id"]}}
    });
    let i = json!({"document": {"user": {}}, "schema": schema}).to_string();
    let v = call(&i);
    assert_eq!(v["valid"], false);
    assert!(v["error_count"].as_u64().expect("count") > 0);
}

#[test]
fn array_items_validation() {
    let schema = json!({"type": "array", "items": {"type": "integer"}});
    let i = json!({"document": [1, "two", 3], "schema": schema}).to_string();
    let v = call(&i);
    assert_eq!(v["valid"], false);
    assert_eq!(v["error_count"], 1);
}

#[test]
fn enum_validation() {
    let schema = json!({"type": "string", "enum": ["a", "b", "c"]});
    let i = json!({"document": "d", "schema": schema}).to_string();
    let v = call(&i);
    assert_eq!(v["valid"], false);
    assert!(v["error_count"].as_u64().expect("count") > 0);
}

#[test]
fn invalid_schema_error() {
    let i = json!({"document": {}, "schema": null}).to_string();
    let err = handle(&i).unwrap_err();
    assert!(err.contains("invalid schema"), "got: {err}");
}

#[test]
fn empty_document_against_empty_schema() {
    let i = json!({"document": {}, "schema": {}}).to_string();
    let v = call(&i);
    assert_eq!(v["valid"], true);
}

#[test]
fn multiple_errors() {
    let schema = json!({
        "type": "object",
        "properties": {
            "a": {"type": "integer"},
            "b": {"type": "string"},
            "c": {"type": "boolean"}
        }
    });
    let i = json!({"document": {"a": "x", "b": 1, "c": "x"}, "schema": schema}).to_string();
    let v = call(&i);
    assert_eq!(v["valid"], false);
    assert_eq!(v["error_count"], 3);
}
