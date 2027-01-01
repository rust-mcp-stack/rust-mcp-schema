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

#[test]
fn result_type_helpers_and_traits() {
    let default_rt = ResultType::default();
    assert_eq!(default_rt, "complete");
    assert_eq!(&default_rt, "complete");
    assert_eq!(default_rt, *ResultType::COMPLETE);
    assert_eq!(default_rt.as_str(), "complete");
    assert_eq!(default_rt.as_ref(), "complete");
    assert_eq!(default_rt.to_string(), "complete");
    assert!(default_rt.is_complete());
    assert!(!default_rt.is_input_required());
    assert_eq!(String::from(default_rt), "complete".to_string());

    let input_required = ResultType::input_required();
    assert_eq!(input_required, ResultType::INPUT_REQUIRED);
    assert!(input_required.is_input_required());
    assert!(!input_required.is_complete());

    let unknown = ResultType("future_type".to_string());
    assert_eq!(unknown.as_str(), "future_type");
    assert!(!unknown.is_complete());
    assert!(!unknown.is_input_required());
}

#[test]
fn complete_result_new_and_with_meta() {
    let completion = CompleteResultCompletion {
        has_more: Some(false),
        total: Some(1),
        values: vec!["en".to_string()],
    };
    let result = CompleteResult::new(completion).with_meta(Some(ResultMetaObject::default()));

    assert_eq!(result.result_type, ResultType::COMPLETE);
    assert!(result.meta.is_some());

    let wire = serde_json::to_value(&result).expect("CompleteResult should serialize");
    assert_eq!(wire["resultType"], "complete");
    assert_eq!(wire["completion"]["values"], json!(["en"]));
    assert!(wire.get("_meta").is_some());
}

#[test]
fn input_required_result_new_and_default() {
    let result = InputRequiredResult::new()
        .with_request_state("state-1")
        .with_input_requests(InputRequests(Default::default()))
        .with_meta(Some(ResultMetaObject::default()));

    assert_eq!(result.result_type, ResultType::INPUT_REQUIRED);
    assert_eq!(result.request_state.as_deref(), Some("state-1"));
    assert!(result.input_requests.is_some());
    assert!(result.meta.is_some());

    let wire = serde_json::to_value(&result).expect("InputRequiredResult should serialize");
    assert_eq!(wire["resultType"], "input_required");
    assert_eq!(wire["requestState"], "state-1");

    let defaulted = InputRequiredResult::default();
    assert_eq!(defaulted.result_type, ResultType::INPUT_REQUIRED);
}

#[test]
fn generic_result_complete_and_with_meta() {
    let result = Result::complete().with_meta(Some(ResultMetaObject::default()));
    assert_eq!(result.result_type, ResultType::COMPLETE);
    assert!(result.meta.is_some());
    assert!(result.extra.is_none());

    let wire = serde_json::to_value(&result).expect("Result should serialize");
    assert_eq!(wire["resultType"], "complete");
    assert!(wire.get("_meta").is_some());
}

#[test]
fn cache_scope_defaults_are_private() {
    assert_eq!(CacheableResultCacheScope::default(), CacheableResultCacheScope::Private);
    assert_eq!(DiscoverResultCacheScope::default(), DiscoverResultCacheScope::Private);
    assert_eq!(ListPromptsResultCacheScope::default(), ListPromptsResultCacheScope::Private);
    assert_eq!(
        ListResourceTemplatesResultCacheScope::default(),
        ListResourceTemplatesResultCacheScope::Private
    );
    assert_eq!(
        ListResourcesResultCacheScope::default(),
        ListResourcesResultCacheScope::Private
    );
    assert_eq!(ListToolsResultCacheScope::default(), ListToolsResultCacheScope::Private);
    assert_eq!(ReadResourceResultCacheScope::default(), ReadResourceResultCacheScope::Private);
}

#[test]
fn list_result_constructors_builders_and_defaults() {
    let tools = ListToolsResult::new(vec![]);
    assert_eq!(tools.result_type, ResultType::COMPLETE);
    assert_eq!(tools.cache_scope, ListToolsResultCacheScope::Private);
    assert_eq!(tools.ttl_ms, 0);
    assert!(tools.next_cursor.is_none());
    assert!(tools.meta.is_none());

    let tools_built = ListToolsResult::default()
        .with_cache_scope(ListToolsResultCacheScope::Public)
        .with_ttl_ms(300_000)
        .with_next_cursor("cursor-1")
        .with_meta(Some(ResultMetaObject::default()));
    assert_eq!(tools_built.cache_scope, ListToolsResultCacheScope::Public);
    assert_eq!(tools_built.ttl_ms, 300_000);
    assert_eq!(tools_built.next_cursor.as_deref(), Some("cursor-1"));
    assert!(tools_built.meta.is_some());
    let wire = serde_json::to_value(&tools_built).expect("ListToolsResult should serialize");
    assert_eq!(wire["resultType"], "complete");
    assert_eq!(wire["cacheScope"], "public");
    assert_eq!(wire["ttlMs"], 300_000);
    assert_eq!(wire["nextCursor"], "cursor-1");

    let resources = ListResourcesResult::default()
        .with_cache_scope(ListResourcesResultCacheScope::Public)
        .with_ttl_ms(60_000)
        .with_next_cursor("r-1")
        .with_meta(Some(ResultMetaObject::default()));
    assert_eq!(resources.result_type, ResultType::COMPLETE);
    assert_eq!(resources.cache_scope, ListResourcesResultCacheScope::Public);
    assert_eq!(resources.ttl_ms, 60_000);
    assert_eq!(resources.next_cursor.as_deref(), Some("r-1"));
    assert!(resources.meta.is_some());

    let templates = ListResourceTemplatesResult::default()
        .with_cache_scope(ListResourceTemplatesResultCacheScope::Public)
        .with_ttl_ms(30_000)
        .with_next_cursor("t-1")
        .with_meta(Some(ResultMetaObject::default()));
    assert_eq!(templates.result_type, ResultType::COMPLETE);
    assert_eq!(templates.cache_scope, ListResourceTemplatesResultCacheScope::Public);
    assert_eq!(templates.ttl_ms, 30_000);
    assert_eq!(templates.next_cursor.as_deref(), Some("t-1"));
    assert!(templates.meta.is_some());

    let prompts = ListPromptsResult::default()
        .with_cache_scope(ListPromptsResultCacheScope::Public)
        .with_ttl_ms(10_000)
        .with_next_cursor("p-1")
        .with_meta(Some(ResultMetaObject::default()));
    assert_eq!(prompts.result_type, ResultType::COMPLETE);
    assert_eq!(prompts.cache_scope, ListPromptsResultCacheScope::Public);
    assert_eq!(prompts.ttl_ms, 10_000);
    assert_eq!(prompts.next_cursor.as_deref(), Some("p-1"));
    assert!(prompts.meta.is_some());
}

#[test]
fn read_prompt_discover_and_subscriptions_constructors() {
    let read = ReadResourceResult::default()
        .with_cache_scope(ReadResourceResultCacheScope::Public)
        .with_ttl_ms(3_600_000)
        .with_meta(Some(ResultMetaObject::default()));
    assert_eq!(read.result_type, ResultType::COMPLETE);
    assert_eq!(read.cache_scope, ReadResourceResultCacheScope::Public);
    assert_eq!(read.ttl_ms, 3_600_000);
    assert!(read.meta.is_some());

    let prompt = GetPromptResult::default()
        .with_description("Prompt description")
        .with_meta(Some(ResultMetaObject::default()));
    assert_eq!(prompt.result_type, ResultType::COMPLETE);
    assert_eq!(prompt.description.as_deref(), Some("Prompt description"));
    assert!(prompt.meta.is_some());

    let discover = DiscoverResult::new(ServerCapabilities::default(), vec!["2026-07-28".to_string()])
        .with_instructions("Use carefully")
        .with_cache_scope(DiscoverResultCacheScope::Public)
        .with_ttl_ms(120_000)
        .with_meta(Some(ResultMetaObject::default()));
    assert_eq!(discover.result_type, ResultType::COMPLETE);
    assert_eq!(discover.instructions.as_deref(), Some("Use carefully"));
    assert_eq!(discover.cache_scope, DiscoverResultCacheScope::Public);
    assert_eq!(discover.ttl_ms, 120_000);
    assert_eq!(discover.supported_versions, vec!["2026-07-28"]);
    assert!(discover.meta.is_some());

    let sub = SubscriptionsListenResult::new(SubscriptionsListenResultMetaObject {
        io_modelcontextprotocol_server_info: None,
        io_modelcontextprotocol_subscription_id: RequestId::Integer(1),
        extra: None,
    });
    assert_eq!(sub.result_type, ResultType::COMPLETE);
    let wire = serde_json::to_value(&sub).expect("SubscriptionsListenResult should serialize");
    assert_eq!(wire["resultType"], "complete");
}
