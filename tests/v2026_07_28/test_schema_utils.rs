use rust_mcp_schema::*;
use serde_json::{json, Value};

fn map_from_json(value: Value) -> serde_json::Map<String, Value> {
    value.as_object().expect("test schema must be a JSON object").clone()
}

fn parse(value: Value) -> std::result::Result<PrimitiveSchemaDefinition, RpcError> {
    PrimitiveSchemaDefinition::try_from(&map_from_json(value))
}

fn assert_rejected(value: Value) {
    assert!(parse(value.clone()).is_err(), "expected schema to be rejected: {value}");
}

#[test]
fn nullable_any_of_primitives_project_to_non_null_variant() {
    let string = parse(json!({
        "anyOf": [{ "type": "string" }, { "type": "null" }]
    }))
    .expect("nullable string should parse");
    assert!(matches!(string, PrimitiveSchemaDefinition::StringSchema(_)));

    let boolean = parse(json!({
        "anyOf": [{ "type": "null" }, { "type": "boolean", "default": true }]
    }))
    .expect("nullable boolean should parse");
    match boolean {
        PrimitiveSchemaDefinition::BooleanSchema(schema) => assert_eq!(schema.default, Some(true)),
        other => panic!("expected BooleanSchema, got {other:?}"),
    }

    let integer = parse(json!({
        "anyOf": [{ "type": "integer" }, { "type": "null" }]
    }))
    .expect("nullable integer should parse");
    match integer {
        PrimitiveSchemaDefinition::NumberSchema(schema) => assert_eq!(schema.type_, NumberSchemaType::Integer),
        other => panic!("expected NumberSchema(integer), got {other:?}"),
    }

    let number = parse(json!({
        "anyOf": [{ "type": "number" }, { "type": "null" }]
    }))
    .expect("nullable number should parse");
    match number {
        PrimitiveSchemaDefinition::NumberSchema(schema) => assert_eq!(schema.type_, NumberSchemaType::Number),
        other => panic!("expected NumberSchema(number), got {other:?}"),
    }
}

#[test]
fn nullable_any_of_preserves_wrapper_metadata_and_wrapper_wins() {
    let parsed = parse(json!({
        "anyOf": [
            {
                "type": "string",
                "title": "Branch title",
                "description": "Branch description",
                "default": "branch-default",
                "minLength": 1,
                "maxLength": 5,
                "format": "date"
            },
            { "type": "null" }
        ],
        "title": "Wrapper title",
        "description": "Wrapper description",
        "default": "wrapper-default",
        "minLength": 2,
        "maxLength": 10,
        "format": "date-time"
    }))
    .expect("nullable string with metadata should parse");

    match parsed {
        PrimitiveSchemaDefinition::StringSchema(schema) => {
            assert_eq!(schema.title.as_deref(), Some("Wrapper title"));
            assert_eq!(schema.description.as_deref(), Some("Wrapper description"));
            assert_eq!(schema.default.as_deref(), Some("wrapper-default"));
            assert_eq!(schema.min_length, Some(2));
            assert_eq!(schema.max_length, Some(10));
            assert_eq!(schema.format, Some(StringSchemaFormat::DateTime));
        }
        other => panic!("expected StringSchema, got {other:?}"),
    }

    let parsed = parse(json!({
        "anyOf": [
            {
                "type": "integer",
                "title": "Branch title",
                "description": "Branch description",
                "minimum": 1,
                "maximum": 5,
                "default": 1
            },
            { "type": "null" }
        ],
        "title": "Wrapper title",
        "description": "Wrapper description",
        "minimum": 2,
        "maximum": 10,
        "default": 7
    }))
    .expect("nullable integer with metadata should parse");

    match parsed {
        PrimitiveSchemaDefinition::NumberSchema(schema) => {
            assert_eq!(schema.title.as_deref(), Some("Wrapper title"));
            assert_eq!(schema.description.as_deref(), Some("Wrapper description"));
            assert_eq!(schema.minimum, Some(2.0));
            assert_eq!(schema.maximum, Some(10.0));
            assert_eq!(schema.default, Some(7.0));
        }
        other => panic!("expected NumberSchema, got {other:?}"),
    }
}

#[test]
fn nullable_legacy_type_unions_project_in_both_orders() {
    for schema in [
        json!({ "type": ["string", "null"], "title": "Name" }),
        json!({ "type": ["null", "string"], "title": "Name" }),
    ] {
        match parse(schema).expect("nullable string union should parse") {
            PrimitiveSchemaDefinition::StringSchema(string) => assert_eq!(string.title.as_deref(), Some("Name")),
            other => panic!("expected StringSchema, got {other:?}"),
        }
    }

    for schema in [json!({ "type": ["integer", "null"] }), json!({ "type": ["null", "integer"] })] {
        match parse(schema).expect("nullable integer union should parse") {
            PrimitiveSchemaDefinition::NumberSchema(number) => {
                assert_eq!(number.type_, NumberSchemaType::Integer)
            }
            other => panic!("expected NumberSchema, got {other:?}"),
        }
    }

    match parse(json!({ "type": ["boolean", "null"] })).expect("nullable boolean union should parse") {
        PrimitiveSchemaDefinition::BooleanSchema(schema) => assert_eq!(schema.type_(), "boolean"),
        other => panic!("expected BooleanSchema, got {other:?}"),
    }
}

#[test]
fn nullable_enum_and_multi_select_schemas_project() {
    match parse(json!({
        "anyOf": [
            { "type": "string", "enum": ["draft", "published"] },
            { "type": "null" }
        ],
        "title": "Status"
    }))
    .expect("nullable single-select enum should parse")
    {
        PrimitiveSchemaDefinition::UntitledSingleSelectEnumSchema(schema) => {
            assert_eq!(schema.enum_, vec!["draft", "published"]);
            assert_eq!(schema.title.as_deref(), Some("Status"));
        }
        other => panic!("expected UntitledSingleSelectEnumSchema, got {other:?}"),
    }

    match parse(json!({
        "anyOf": [
            {
                "type": "array",
                "items": { "type": "string", "enum": ["read", "write"] },
                "minItems": 1
            },
            { "type": "null" }
        ],
        "maxItems": 2
    }))
    .expect("nullable multi-select enum should parse")
    {
        PrimitiveSchemaDefinition::UntitledMultiSelectEnumSchema(schema) => {
            assert_eq!(schema.min_items, Some(1));
            assert_eq!(schema.max_items, Some(2));
            assert_eq!(schema.items.enum_, vec!["read", "write"]);
        }
        other => panic!("expected UntitledMultiSelectEnumSchema, got {other:?}"),
    }

    match parse(json!({
        "type": ["array", "null"],
        "items": { "type": "string", "enum": ["a", "b"] }
    }))
    .expect("legacy nullable array union should parse")
    {
        PrimitiveSchemaDefinition::UntitledMultiSelectEnumSchema(schema) => {
            assert_eq!(schema.items.enum_, vec!["a", "b"]);
        }
        other => panic!("expected UntitledMultiSelectEnumSchema, got {other:?}"),
    }
}

#[test]
fn ambiguous_and_multi_branch_schemas_are_rejected() {
    assert_rejected(json!({
        "anyOf": [{ "type": "string" }, { "type": "integer" }]
    }));
    assert_rejected(json!({
        "anyOf": [{ "type": "string" }, { "type": "null" }, { "type": "integer" }]
    }));
    assert_rejected(json!({
        "anyOf": [{ "type": "string" }, "null"]
    }));
    assert_rejected(json!({
        "anyOf": [{ "type": "null" }]
    }));
}

#[test]
fn malformed_legacy_unions_and_type_any_of_conflicts_are_rejected() {
    assert_rejected(json!({ "type": ["null"] }));
    assert_rejected(json!({ "type": ["string", "null", "integer"] }));
    assert_rejected(json!({ "type": ["string", "integer"] }));
    assert_rejected(json!({ "type": ["null", "null"] }));
    assert_rejected(json!({ "type": ["string", 1] }));
    assert_rejected(json!({
        "type": "string",
        "anyOf": [{ "type": "string" }, { "type": "null" }]
    }));
}

#[test]
fn nullable_unsupported_shapes_still_return_errors() {
    assert_rejected(json!({
        "anyOf": [{ "type": "object" }, { "type": "null" }]
    }));
    assert_rejected(json!({ "type": ["object", "null"] }));
    assert_rejected(json!({
        "anyOf": [{ "type": "array", "items": { "type": "string" } }, { "type": "null" }]
    }));
}
