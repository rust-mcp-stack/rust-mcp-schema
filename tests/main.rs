#[cfg(any(feature = "2024_11_05", feature = "2025_03_26", feature = "2025_06_18"))]
mod before_2025_11_25;

#[cfg(feature = "2025_11_25")]
mod v2025_11_25;

#[cfg(any(feature = "2025_11_25", feature = "draft"))]
#[path = "v2025_11_25/test_schema_utils.rs"]
mod test_schema_utils_v2025;

#[cfg(feature = "2026_07_28")]
mod v2026_07_28;
