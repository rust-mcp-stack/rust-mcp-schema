#[cfg(any(feature = "2025_11_25", feature = "draft"))]
mod tests_schema_utils {
    #[cfg(feature = "2025_11_25")]
    use rust_mcp_schema::mcp_2025_11_25::*;
    #[cfg(all(feature = "draft", not(feature = "2025_11_25")))]
    use rust_mcp_schema::mcp_draft::*;
    use serde_json::{json, Value};

    // Helper to extract the inner map from a JSON value
    fn map_from_json(value: Value) -> serde_json::Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    fn parse(value: Value) -> std::result::Result<PrimitiveSchemaDefinition, RpcError> {
        PrimitiveSchemaDefinition::try_from(&map_from_json(value))
    }

    fn assert_rejected(value: Value) {
        assert!(parse(value.clone()).is_err(), "expected schema to be rejected: {value}");
    }

    #[test]
    fn test_string_schema_minimal() {
        let map = map_from_json(json!({
            "type": "string"
        }));

        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();
        match result {
            PrimitiveSchemaDefinition::StringSchema(s) => {
                assert_eq!(s.type_(), "string");
                assert!(s.default.is_none());
                assert!(s.title.is_none());
                assert!(s.description.is_none());
                assert!(s.max_length.is_none());
                assert!(s.min_length.is_none());
                assert!(s.format.is_none());
            }
            _ => panic!("Expected StringSchema"),
        }
    }

    #[test]
    fn test_string_schema_full() {
        let map = map_from_json(json!({
            "type": "string",
            "title": "Username",
            "description": "User's username",
            "default": "guest",
            "minLength": 3,
            "maxLength": 20,
            "format": "byte"
        }));

        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();
        if let PrimitiveSchemaDefinition::StringSchema(s) = result {
            assert_eq!(s.type_(), "string");
            assert_eq!(s.title.as_deref(), Some("Username"));
            assert_eq!(s.description.as_deref(), Some("User's username"));
            assert_eq!(s.default.as_deref(), Some("guest"));
            assert_eq!(s.min_length, Some(3));
            assert_eq!(s.max_length, Some(20));
            #[cfg(not(any(feature = "2025_11_25", feature = "draft")))]
            assert_eq!(s.format, Some(StringSchemaFormat::Byte));
        } else {
            panic!("Expected StringSchema");
        }
    }

    #[test]
    fn test_number_schema_minimal() {
        let map = map_from_json(json!({
            "type": "integer"
        }));

        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();
        match result {
            PrimitiveSchemaDefinition::NumberSchema(n) => {
                assert_eq!(n.type_, NumberSchemaType::Integer);
            }
            _ => panic!("Expected NumberSchema"),
        }
    }

    #[test]
    fn test_number_schema_full() {
        let map = map_from_json(json!({
            "type": "number",
            "title": "Age",
            "description": "Age in years",
            "minimum": 0,
            "maximum": 130,
            "default": 25
        }));

        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();
        if let PrimitiveSchemaDefinition::NumberSchema(n) = result {
            assert_eq!(n.type_, NumberSchemaType::Number);
            assert_eq!(n.title.as_deref(), Some("Age"));
            assert_eq!(n.minimum, Some(0.0));
            assert_eq!(n.maximum, Some(130.0));
            assert_eq!(n.default, Some(25.0));
        } else {
            panic!("Expected NumberSchema");
        }
    }

    #[test]
    fn test_boolean_schema() {
        let map = map_from_json(json!({
            "type": "boolean",
            "title": "Is Active",
            "default": true
        }));

        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();
        if let PrimitiveSchemaDefinition::BooleanSchema(b) = result {
            assert_eq!(b.type_(), "boolean");
            assert_eq!(b.default, Some(true));
            assert_eq!(b.title.as_deref(), Some("Is Active"));
        } else {
            panic!("Expected BooleanSchema");
        }
    }

    #[test]
    fn test_untitled_single_select_enum_schema() {
        let map = map_from_json(json!({
            "type": "string",
            "enum": ["red", "green", "blue"],
            "default": "green"
        }));

        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();
        match result {
            PrimitiveSchemaDefinition::UntitledSingleSelectEnumSchema(e) => {
                assert_eq!(e.type_(), "string");
                assert_eq!(e.enum_, vec!["red", "green", "blue"]);
                assert_eq!(e.default.as_deref(), Some("green"));
            }
            _ => panic!("Expected UntitledSingleSelectEnumSchema"),
        }
    }

    #[test]
    fn test_titled_single_select_enum_schema() {
        let map = map_from_json(json!({
            "type": "string",
            "oneOf": [
                { "const": "admin", "title": "Administrator" },
                { "const": "user",  "title": "Regular User" }
            ],
            "default": "user"
        }));

        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();
        match result {
            PrimitiveSchemaDefinition::TitledSingleSelectEnumSchema(e) => {
                assert_eq!(e.one_of.len(), 2);
                assert_eq!(e.one_of[0].const_, "admin");
                assert_eq!(e.one_of[0].title, "Administrator");
                assert_eq!(e.default.as_deref(), Some("user"));
            }
            _ => panic!("Expected TitledSingleSelectEnumSchema"),
        }
    }

    #[test]
    fn test_untitled_multi_select_enum_schema() {
        let map = map_from_json(json!({
            "type": "array",
            "items": { "type": "string", "enum": ["read", "write", "delete"] },
            "minItems": 1,
            "maxItems": 3,
            "default": ["read"]
        }));

        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();
        match result {
            PrimitiveSchemaDefinition::UntitledMultiSelectEnumSchema(e) => {
                assert_eq!(e.min_items, Some(1));
                assert_eq!(e.max_items, Some(3));
                assert_eq!(e.default, vec!["read"]);
                let UntitledMultiSelectEnumSchemaItems { enum_, .. } = &e.items;
                assert_eq!(*enum_, vec!["read", "write", "delete"]);
            }
            _ => panic!("Expected UntitledMultiSelectEnumSchema"),
        }
    }

    #[test]
    fn test_titled_multi_select_enum_schema() {
        let map = map_from_json(json!({
            "type": "array",
            "items": {
                "anyOf": [
                    { "const": "admin", "title": "Admin Role" },
                    { "const": "editor", "title": "Editor" }
                ]
            },
            "default": ["editor"]
        }));

        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();

        match result {
            PrimitiveSchemaDefinition::TitledMultiSelectEnumSchema(e) => {
                assert_eq!(e.default, vec!["editor"]);
                let TitledMultiSelectEnumSchemaItems { any_of } = &e.items;
                assert_eq!(any_of.len(), 2);
                assert_eq!(any_of[0].const_, "admin");
                assert_eq!(any_of[0].title, "Admin Role");
            }
            _ => panic!("Expected TitledMultiSelectEnumSchema"),
        }
    }

    #[test]
    fn test_legacy_titled_enum_schema() {
        let map = map_from_json(json!({
            "type": "string",
            "enum": ["draft", "published"],
            "enumNames": ["Draft", "Published"],
            "default": "draft",
            "title": "Status"
        }));

        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();
        match result {
            PrimitiveSchemaDefinition::LegacyTitledEnumSchema(e) => {
                assert_eq!(e.enum_, vec!["draft", "published"]);
                assert_eq!(e.enum_names, vec!["Draft", "Published"]);
                assert_eq!(e.default.as_deref(), Some("draft"));
                assert_eq!(e.title.as_deref(), Some("Status"));
            }
            _ => panic!("Expected LegacyTitledEnumSchema"),
        }
    }

    #[test]
    fn test_invalid_schema_rejected() {
        // Missing type
        let map = map_from_json(json!({
            "title": "Bad"
        }));

        let err = PrimitiveSchemaDefinition::try_from(&map);
        assert!(err.is_err());

        // Wrong type
        let map2 = map_from_json(json!({
            "type": "object"
        }));
        assert!(PrimitiveSchemaDefinition::try_from(&map2).is_err());
    }

    #[test]
    fn test_priority_of_variants() {
        // This tests that more specific schemas are matched before generic ones
        // For example: a schema with "oneOf" should be TitledSingleSelect, not fall into StringSchema

        let titled_single = json!({
            "type": "string",
            "oneOf": [{ "const": "yes", "title": "Yes" }],
            "title": "Confirmed?"
        });

        let map = map_from_json(titled_single);
        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();
        assert!(matches!(result, PrimitiveSchemaDefinition::TitledSingleSelectEnumSchema(_)));

        let untitled_enum = json!({
            "type": "string",
            "enum": ["a", "b"]
        });

        let map = map_from_json(untitled_enum);
        let result = PrimitiveSchemaDefinition::try_from(&map).unwrap();
        assert!(matches!(result, PrimitiveSchemaDefinition::UntitledSingleSelectEnumSchema(_)));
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
        .expect("nullable string with metadata should parse")
        {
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

        match parse(json!({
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
        .expect("nullable integer with metadata should parse")
        {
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
    fn nullable_unsupported_shapes_return_errors() {
        assert_rejected(json!({
            "anyOf": [{ "type": "object" }, { "type": "null" }]
        }));
        assert_rejected(json!({ "type": ["object", "null"] }));
        assert_rejected(json!({
            "anyOf": [{ "type": "array", "items": { "type": "string" } }, { "type": "null" }]
        }));
    }
}

#[cfg(feature = "2025_11_25")]
#[test]
fn adhoc() {
    use rust_mcp_schema::mcp_2025_11_25::schema_utils::*;
    use rust_mcp_schema::mcp_2025_11_25::*;

    let str = r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{"sampling":{},"elicitation":{},"roots":{"listChanged":true}},"clientInfo":{"name":"inspector-client","version":"0.17.2"}}}"#;

    let msg: ClientMessage = serde_json::from_str(str).unwrap();
    assert!(matches!(
        msg,
        ClientMessage::Request(ClientJsonrpcRequest::InitializeRequest(_))
    ));

    let msg: ClientJsonrpcRequest = serde_json::from_str(str).unwrap();
    assert!(matches!(msg, ClientJsonrpcRequest::InitializeRequest(_)));

    let msg: ClientRequest = serde_json::from_str(str).unwrap();
    assert!(matches!(msg, ClientRequest::InitializeRequest(_)));
}
