use gdal::dataset::ThreadSafeDataset;
use std::path::{Path, PathBuf};

/// Returns the fully qualified path to `filename` in `${CARGO_MANIFEST_DIR}/fixtures`.
fn fixture(filename: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(filename)
}

// FR-1: "ThreadSafeDataset struct with open() method"
// bead workspace-2tc.46.1
#[test]
fn test_thread_safe_dataset_open_succeeds() {
    let path = fixture("roads.geojson");
    let result = ThreadSafeDataset::open(path);
    assert!(
        result.is_ok(),
        "ThreadSafeDataset::open should succeed for valid file"
    );
}

// FR-1: "ThreadSafeDataset struct with open() method"
// bead workspace-2tc.46.1
#[test]
fn test_thread_safe_dataset_accessor() {
    let path = fixture("roads.geojson");
    let ts_dataset = ThreadSafeDataset::open(path).expect("Failed to open thread-safe dataset");
    let dataset = ts_dataset.dataset();
    // dataset() accessor should return a valid Dataset reference
    // We can call methods on it to verify it works
    let count = dataset.raster_count();
    assert_eq!(
        count, 0,
        "roads.geojson is a vector dataset with no rasters"
    );
}

// EDGE-1: "Open should fail for non-existent file"
// bead workspace-2tc.46.1
#[test]
fn test_thread_safe_dataset_open_nonexistent_fails() {
    let path = fixture("nonexistent_file_that_does_not_exist_12345.geojson");
    let result = ThreadSafeDataset::open(path);
    assert!(
        result.is_err(),
        "ThreadSafeDataset::open should fail for non-existent path"
    );
}

// FR-2: "using GDAL_OF_THREAD_SAFE flag (RFC 101)"
// bead workspace-2tc.46.1
#[test]
fn test_gdal_of_thread_safe_constant_exists() {
    let flag = gdal::dataset::GDAL_OF_THREAD_SAFE;
    assert_eq!(
        flag, 0x400,
        "GDAL_OF_THREAD_SAFE should be 0x400 per RFC 101"
    );
}
