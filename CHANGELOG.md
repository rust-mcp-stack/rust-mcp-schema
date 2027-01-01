# Changelog

## [2.3.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v2.2.0...v2.3.0) (2027-01-01)


### 🚀 Features

* **schema-utils:** Add cache scope defaults and result builders ([#124](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/124)) ([d1dada7](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/d1dada7dec0dbeb01bfa7ac6111465d17704b3ea))

## [2.2.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v2.1.0...v2.2.0) (2027-01-01)


### 🚀 Features

* **schema-utils:** Add ResultType helpers and result constructors ([#122](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/122)) ([396d382](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/396d3821a8a19158a0091b49e4f9f3817909460e))

## [2.1.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v2.0.0...v2.1.0) (2026-12-22)


### 🚀 Features

* **schema-utils:** Accept nullable Option wrappers in ([10af3f5](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/10af3f5c7eec8d846fd9b3b88cf3ff08a9731be8))

## [2.0.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v1.0.0...v2.0.0) (2026-08-22)


### ⚠ BREAKING CHANGES

* support MCP schema 2026-07-28 and make it the default (v2.0.0) ([#119](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/119))

### 🚀 Features

* Support MCP schema 2026-07-28 and make it the default (v2.0.0) ([#119](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/119)) ([a764b2d](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/a764b2d8a14cd2c76498d5fa681981bcfa638a74))

## [1.0.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.10.3...v1.0.0) (2026-08-17)


### ⚠ BREAKING CHANGES

* remove deprecated items for v1.0.0 ([#117](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/117))

### ⚙️ Miscellaneous Chores

* Remove deprecated items for v1.0.0 ([#117](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/117)) ([1483956](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/14839562de67aca3f4dfc9b6f367d43ede3b75f6))

## [0.10.3](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.10.2...v0.10.3) (2026-06-24)


### 🚀 Features

* Add `ContentBlock` embedded resource helpers and fix `NumberSchema` field types ([#115](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/115)) ([c63a2db](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/c63a2dba1dbe82472501c6841d7847003d4fbc35))

## [0.10.2](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.10.1...v0.10.2) (2026-06-21)


### 🐛 Bug Fixes

* Use f64 for numeric schema fields ([#113](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/113)) ([9459ed8](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/9459ed8add99d09f37b23f5007cdbaa5e5bb55c0))

## [0.10.1](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.10.0...v0.10.1) (2026-05-18)


### Bug Fixes

* incorrect NotificationFromServer method name mapping ([#111](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/111)) ([98054fe](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/98054feffb07c4da54e6ed13ceb5d4e3b549b929))

## [0.10.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.9.6...v0.10.0) (2026-03-13)


### ⚠ BREAKING CHANGES

* using BTreeMap for deterministic serialization ([#108](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/108))

### Features

* using BTreeMap for deterministic serialization ([#108](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/108)) ([3401552](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/3401552e3f3a8200b2adad728254af9d80ff6c74))

## [0.9.6](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.9.5...v0.9.6) (2026-03-10)


### Features

* update MCP schema to latest version and add method() to RpcMessage trait ([#106](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/106)) ([0e1f53a](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/0e1f53abaaf9e294958fb66d169651ac96694449))

## [0.9.5](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.9.4...v0.9.5) (2026-01-23)


### Features

* add new helper functions for creating CallToolResult ([c002acb](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/c002acb6b532dee110e4e934799a08e59d74db9e))
* improving the ProtocolVersion enum and adopting upcoming changes ([2dea3a6](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/2dea3a6f4f28f3206f12a5ce23a3f66dd7418c15))

## [0.9.4](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.9.3...v0.9.4) (2026-01-01)


### Features

* introduce convenience methods for better resource support ([#102](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/102)) ([5a966b3](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/5a966b3dd96a8f32310bd1a26ebb5bd7173e4033))

## [0.9.3](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.9.2...v0.9.3) (2025-12-29)


### Bug Fixes

* capability check for ServerCapabilities ([6785e92](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/6785e920e016f0def74f93cd79030d0ad011348a))

## [0.9.2](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.9.1...v0.9.2) (2025-12-29)


### Features

* enhance schema utils implementation ([#99](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/99)) ([31aef12](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/31aef128508f46329a92afaa2eb8512befa15150))

## [0.9.1](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.9.0...v0.9.1) (2025-12-14)


### Features

* enhance schema-utils conversion implementations for elicitation types ([#97](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/97)) ([23706cb](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/23706cb45530a095afd57a47b8bd11644dc479f6))

## [0.9.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.8.0...v0.9.0) (2025-12-13)


### ⚠ BREAKING CHANGES

* improve schema_utils, generqted new schema sets ([#95](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/95))

### Features

* improve schema_utils, generqted new schema sets ([#95](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/95)) ([afa6a7b](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/afa6a7b72453819b651594b34dfad5d4f4890f00))

## [0.8.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.7.5...v0.8.0) (2025-12-01)


### ⚠ BREAKING CHANGES

* support mcp protocol version 2025-11-25  ([#93](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/93))

### Features

* support mcp protocol version 2025-11-25  ([#93](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/93)) ([6c7b555](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/6c7b5555e4823b8cfb98da39d6d07d71c741d599))

## [0.7.5](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.7.4...v0.7.5) (2025-10-03)


### Features

* added method value validation and more strickt restriction on const values ([#91](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/91)) ([5b81b64](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/5b81b64cf06a12b2c2dd6bc57ccae21c630e2383))
* **validation:** support validation for subtypes of `ServerRequest` enum. ([#81](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/81)) ([83ad262](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/83ad262d425d5b9de694a2e68385fa5b68c4f155))

## [0.7.4](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.7.3...v0.7.4) (2025-09-17)


### Features

* elicit helper methods ([#88](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/88)) ([d8df8d0](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/d8df8d06b626ef9519b26f0a4dfd1af1f02603c5))

## [0.7.3](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.7.2...v0.7.3) (2025-08-30)


### Features

* enhance CallToolError API and Introduce is_initialized_notification to ([#85](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/85)) ([83734bf](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/83734bf8a6956c779be6533e3dee16caa45a6884))

## [0.7.2](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.7.1...v0.7.2) (2025-07-27)


### Features

* enhance schema utils types and utilities ([#82](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/82)) ([dc4a364](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/dc4a364533a97dab79b89af2017fcbcb0b42d1c1))

## [0.7.1](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.7.0...v0.7.1) (2025-07-01)


### Features

* implement new utility functions for CallToolResult and TextContent ([#79](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/79)) ([1c8aa34](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/1c8aa34e9e68f0d94c9ab017adcfd55f0e5ed081))

## [0.7.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.6.0...v0.7.0) (2025-06-28)


### ⚠ BREAKING CHANGES

* add support for MCP Schema Version 2025-06-18 ([#77](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/77))

### Features

* add support for MCP Schema Version 2025-06-18 ([#77](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/77)) ([a5ba501](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/a5ba50125d2975e99adbe8803b8888bfcf560320))

## [0.6.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.5.2...v0.6.0) (2025-06-17)


### ⚠ BREAKING CHANGES

* add support for multiple active schema versions with versioned module access ([#73](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/73))

### Features

* add support for multiple active schema versions with versioned module access ([#73](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/73)) ([2570c2b](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/2570c2ba4c5f0f166b5d41158cbb2769a3fe399b))

## [0.5.2](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.5.1...v0.5.2) (2025-05-28)


### Features

* add protocol version enum, update draft version ([#71](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/71)) ([1040b11](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/1040b112e5a81e6b650cbe26dcfdd7c51841539a))

## [0.5.1](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.5.0...v0.5.1) (2025-05-23)


### Features

* update cargo docs to 2025_03_26 version ([dd1763b](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/dd1763bf41cb5411c8f24eb99c76b2e10f6fcd9e))

## [0.5.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.4.0...v0.5.0) (2025-05-22)


### ⚠ BREAKING CHANGES

* update schema default version and latest draft changes ([#68](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/68))

### Features

* update schema default version and latest draft changes ([#68](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/68)) ([279baf2](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/279baf2bb46b42f505ed1ac7e61ff7c50e8dcf5e))

## [0.4.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.3.0...v0.4.0) (2025-04-26)


### ⚠ BREAKING CHANGES

* add new draft version and update 2025_03_26 ([#66](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/66))

### Features

* add new draft version and update 2025_03_26 ([#66](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/66)) ([bc233ea](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/bc233eaffff02630e0bf15bc9b8ae22743a4a734))

## [0.3.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.2.2...v0.3.0) (2025-04-04)


### ⚠ BREAKING CHANGES

* add support for schema version 2025-03-26 ([#62](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/62))

### Features

* add support for schema version 2025-03-26 ([#62](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/62)) ([10aca90](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/10aca90c78467cf68ede3e06ea1f49236244fcf2))
* set default schema version to 2024_11_05 ([#64](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/64)) ([c72d252](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/c72d252e505849256e2262f92caefb445b5b464c))

## [0.2.2](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.2.1...v0.2.2) (2025-03-30)


### Bug Fixes

* update readme, announce rust-mcp-sdk ([#59](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/59)) ([c5c6808](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/c5c6808dd6cff083b435647da2c05306b757b6c7))

## [0.2.1](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.2.0...v0.2.1) (2025-03-23)


### Bug Fixes

* soft deprecate CustomResult variants to suppress warnings ([#57](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/57)) ([069b7a4](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/069b7a4a3f31ffe75359f0ba729fbe9f7dfa18d1))

## [0.2.0](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.11...v0.2.0) (2025-03-22)


### ⚠ BREAKING CHANGES

* improve generated schema, eliminate deprecated methods ([#53](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/53))

### Features

* add associated methods to structs for static values ([#56](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/56)) ([f5a97a3](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/f5a97a3aabf7ddcb18813decd854bed63eec0227))
* improve generated schema, eliminate deprecated methods ([#53](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/53)) ([604de64](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/604de64207d04896a2bbafb6d771b98603a3988d))

## [0.1.11](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.10...v0.1.11) (2025-03-18)


### Features

* add new utility functions for CallToolResultContentItem ([#46](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/46)) ([1fe212c](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/1fe212c38a37033180644d938f38e990126465ea))
* add tool_name() method to CallToolRequest ([#52](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/52)) ([2489d90](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/2489d900acee25efdfbc21066110a59665ab2e7f))
* implement default trait for eligible types ([#51](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/51)) ([92022da](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/92022da588dcaa882debeea1c9ca6c5012f5077f))


### Bug Fixes

* updated release action to keep the readme version updated ([#49](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/49)) ([e8b03cf](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/e8b03cfd8879074b8f0ce35860647782549c190b))

## [0.1.10](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.9...v0.1.10) (2025-03-08)


### Bug Fixes

* custom result deserialization conflict with rust_mcp_schema::Result ([#44](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/44)) ([f141060](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/f14106047ee6fdc499f0915ea2029954cf06d634))

## [0.1.9](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.8...v0.1.9) (2025-03-02)


### Features

* introduce CallToolError ([#39](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/39)) ([7b8672d](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/7b8672d7aecd67448bff7d9f3fa933d25ea845bc))
* new cunstructor and conversion utilities for call tool operations ([#41](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/41)) ([0b8f622](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/0b8f6223ca5fd709ab55f4d7f0f9aef6e81e21b0))


### Bug Fixes

* add missing MCPMessage trait for MessageFromClient ([#43](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/43)) ([48dc8af](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/48dc8af9f677d1675e34bb429d7f493d163d51b6))

## [0.1.8](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.7...v0.1.8) (2025-02-23)


### Features

* add SdkError codes and types ([#37](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/37)) ([034ee8f](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/034ee8f31f86314ff879174b33f41924da5cdb72))
* add utility function for easy detection of initialized notifications ([#38](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/38)) ([39400b6](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/39400b6f13b07a0a59180dcba38cc07249e907f7))
* add utility functions for simplified type conversions ([#33](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/33)) ([7447800](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/74478006769feb8692bf6a62cf51c549eb69863b))
* more type conversion utilities ([#36](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/36)) ([9a0abb9](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/9a0abb9a37cd7feb7555a7f98f23ad6a05c7410e))
* new TryFrom implementation for all standard mcp message variants ([#35](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/35)) ([08854f0](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/08854f07f93da8fe2bcd56bab7c910ac490413d8))

## [0.1.7](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.6...v0.1.7) (2025-02-21)


### Features

* add message_type to MCPMessage trait ([#26](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/26)) ([aca2336](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/aca2336f6fa9258098d934bb5e5205ae12ebed1f))
* implement ToMessage trait ([#31](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/31)) ([435f18b](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/435f18b376db0f368f8995fc5c76f8b95eb75ebe))
* introduce FromMessage trait ([#30](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/30)) ([cc46100](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/cc46100a3e66889f21df919c98abefd4598dfa30))

## [0.1.6](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.5...v0.1.6) (2025-02-17)


### Features

* implement new utility functions ([#24](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/24)) ([859b5db](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/859b5dbf4705774dd3f73f50f870aaa573ba624b))


### Bug Fixes

* implemented Error trait for JsonrpcErrorError ([#22](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/22)) ([753bd87](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/753bd87d7b8ccf36a8ca697f7c6c6dacb632a59e))
* serializations to skip None Params ([#25](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/25)) ([1f67654](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/1f67654a3a755d06a5b7dda1577d6763f4315cd0))

## [0.1.5](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.4...v0.1.5) (2025-02-15)


### Features

* implement builder pattern for JsonrpcErrorError ([#18](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/18)) ([71e63e5](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/71e63e51e01fc934e6388b32c50a46602899fe5d))


### Bug Fixes

* Standardize error types  to conform to JSON-RPC ([#20](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/20)) ([47fd818](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/47fd818867626fe318b410e3adfa4b378c51ce69))

## [0.1.4](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.3...v0.1.4) (2025-02-12)


### Features

* enhance `schema_utils` and `mcp_schema` ([#12](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/12)) ([2dbd271](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/2dbd2714259fb4d31927705565a3a25a3c9e89c0))

## [0.1.3](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.2...v0.1.3) (2025-02-10)


### Bug Fixes

* generated schema and schema_utils ([#10](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/10)) ([c077d75](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/c077d7583f9278622c489d95a20afccca2c9982e))

## [0.1.2](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.1...v0.1.2) (2025-02-09)


### Features

* improve schema utils ([#8](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/8)) ([de51f57](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/de51f57461d12294a330c8f0ec432a6dbc50fcca))

## [0.1.1](https://github.com/rust-mcp-stack/rust-mcp-schema/compare/v0.1.0...v0.1.1) (2025-02-09)


### Bug Fixes

* update cargo toml keywords ([#4](https://github.com/rust-mcp-stack/rust-mcp-schema/issues/4)) ([1b75d86](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/1b75d86ec46c91f398e8265f069f642d59e9ec0e))

## 0.1.0 (2025-02-08)


### Features

* Initial release v0.1.0 ([1a77959](https://github.com/rust-mcp-stack/rust-mcp-schema/commit/1a7795923fac8dca1991a47f161369b30ca382fe))
