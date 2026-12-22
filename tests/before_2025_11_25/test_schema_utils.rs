use rust_mcp_schema::mcp_2025_06_18::*;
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
    match parse(json!({
        "anyOf": [{ "type": "string" }, { "type": "null" }]
    }))
    .expect("nullable string should parse")
    {
        PrimitiveSchemaDefinition::StringSchema(schema) => assert_eq!(schema.type_(), "string"),
        other => panic!("expected StringSchema, got {other:?}"),
    }

    match parse(json!({
        "anyOf": [{ "type": "null" }, { "type": "boolean", "default": true }]
    }))
    .expect("nullable boolean should parse")
    {
        PrimitiveSchemaDefinition::BooleanSchema(schema) => assert_eq!(schema.default, Some(true)),
        other => panic!("expected BooleanSchema, got {other:?}"),
    }

    match parse(json!({
        "anyOf": [{ "type": "integer" }, { "type": "null" }]
    }))
    .expect("nullable integer should parse")
    {
        PrimitiveSchemaDefinition::NumberSchema(schema) => assert_eq!(schema.type_, NumberSchemaType::Integer),
        other => panic!("expected NumberSchema(integer), got {other:?}"),
    }

    match parse(json!({
        "anyOf": [{ "type": "number" }, { "type": "null" }]
    }))
    .expect("nullable number should parse")
    {
        PrimitiveSchemaDefinition::NumberSchema(schema) => assert_eq!(schema.type_, NumberSchemaType::Number),
        other => panic!("expected NumberSchema(number), got {other:?}"),
    }
}

#[test]
fn nullable_any_of_preserves_wrapper_metadata_and_wrapper_wins() {
    match parse(json!({
        "anyOf": [
            {
                "type": "string",
                "title": "Branch title",
                "description": "Branch description",
                "minLength": 1,
                "maxLength": 5,
                "format": "date"
            },
            { "type": "null" }
        ],
        "title": "Wrapper title",
        "description": "Wrapper description",
        "minLength": 2,
        "maxLength": 10,
        "format": "date-time"
    }))
    .expect("nullable string with metadata should parse")
    {
        PrimitiveSchemaDefinition::StringSchema(schema) => {
            assert_eq!(schema.title.as_deref(), Some("Wrapper title"));
            assert_eq!(schema.description.as_deref(), Some("Wrapper description"));
            assert_eq!(schema.min_length, Some(2));
            assert_eq!(schema.max_length, Some(10));
            assert_eq!(schema.format, Some(StringSchemaFormat::DateTime));
        }
        other => panic!("expected StringSchema, got {other:?}"),
    }

    match parse(json!({
        "anyOf": [
            {
                "type": "integer",
                "title": "Branch title",
                "description": "Branch description",
                "minimum": 1,
                "maximum": 5
            },
            { "type": "null" }
        ],
        "title": "Wrapper title",
        "description": "Wrapper description",
        "minimum": 2,
        "maximum": 10
    }))
    .expect("nullable integer with metadata should parse")
    {
        PrimitiveSchemaDefinition::NumberSchema(schema) => {
            assert_eq!(schema.title.as_deref(), Some("Wrapper title"));
            assert_eq!(schema.description.as_deref(), Some("Wrapper description"));
            assert_eq!(schema.minimum, Some(2.0));
            assert_eq!(schema.maximum, Some(10.0));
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
fn nullable_enum_schema_projects() {
    match parse(json!({
        "anyOf": [
            {
                "oneOf": [
                    { "enum": ["draft"], "title": "Draft" },
                    { "enum": ["published"] }
                ]
            },
            { "type": "null" }
        ],
        "title": "Status"
    }))
    .expect("nullable enum schema should parse")
    {
        PrimitiveSchemaDefinition::EnumSchema(schema) => {
            assert_eq!(schema.enum_, vec!["draft", "published"]);
            assert_eq!(schema.enum_names, vec!["Draft", "published"]);
            assert_eq!(schema.title.as_deref(), Some("Status"));
        }
        other => panic!("expected EnumSchema, got {other:?}"),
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
    assert_rejected(json!({
        "type": "string",
        "anyOf": [{ "type": "string" }, { "type": "null" }]
    }));
}

#[test]
fn malformed_legacy_unions_are_rejected() {
    assert_rejected(json!({ "type": ["null"] }));
    assert_rejected(json!({ "type": ["string", "null", "integer"] }));
    assert_rejected(json!({ "type": ["string", "integer"] }));
    assert_rejected(json!({ "type": ["null", "null"] }));
    assert_rejected(json!({ "type": ["string", 1] }));
}

#[test]
fn nullable_unsupported_shapes_return_errors_without_panicking() {
    assert_rejected(json!({
        "anyOf": [{ "type": "object" }, { "type": "null" }]
    }));
    assert_rejected(json!({ "type": ["object", "null"] }));
    assert_rejected(json!({
        "anyOf": [{ "type": "array", "items": { "type": "string" } }, { "type": "null" }]
    }));
    assert_rejected(json!({ "type": ["array", "null"] }));
}
