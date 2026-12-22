#[path = "../common/common.rs"]
pub mod common;

mod miscellaneous;
mod serde_smoke_test;
#[cfg(feature = "2024_11_05")]
mod test_2024_11_05_exclusive;
mod test_deserialize;
#[cfg(feature = "2025_06_18")]
mod test_schema_utils;
mod test_serialize;
