use gdal::dataset::ThreadSafeDataset;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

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

/// FR-1: ThreadSafeDataset MUST implement Send trait
/// workspace-2tc.46.2: Implement Send and Sync for ThreadSafeDataset
///
/// This test verifies that ThreadSafeDataset can be moved to another thread.
/// The compiler will reject this test if ThreadSafeDataset does not implement Send.
#[test]
fn test_thread_safe_dataset_is_send() {
    let path = fixture("roads.geojson");
    let ts_dataset = ThreadSafeDataset::open(path).expect("Failed to open thread-safe dataset");

    // Create a new thread and move ts_dataset into it (requires Send)
    let handle = thread::spawn(move || {
        // If ThreadSafeDataset is not Send, this will fail to compile
        let _dataset_in_thread = ts_dataset;
        42
    });

    let result = handle.join().expect("Thread panicked");
    assert_eq!(result, 42, "Thread should complete successfully");
}

/// FR-2: ThreadSafeDataset MUST implement Sync trait
/// workspace-2tc.46.2: Implement Send and Sync for ThreadSafeDataset
///
/// This test verifies that Arc<ThreadSafeDataset> can be shared across multiple threads.
/// Arc<ThreadSafeDataset> requires ThreadSafeDataset to implement Sync so that &ThreadSafeDataset
/// can be safely shared across threads. The compiler will reject this test if ThreadSafeDataset
/// does not implement Sync.
#[test]
fn test_thread_safe_dataset_is_sync() {
    let path = fixture("roads.geojson");
    let ts_dataset = ThreadSafeDataset::open(path).expect("Failed to open thread-safe dataset");

    // Wrap in Arc to share ownership across threads
    let shared_dataset = Arc::new(ts_dataset);

    // Spawn multiple threads that all reference the same Arc<ThreadSafeDataset>
    // This requires ThreadSafeDataset to implement Sync so that &ThreadSafeDataset can be safely shared
    let handles: Vec<_> = (0..4)
        .map(|i| {
            let dataset_arc = Arc::clone(&shared_dataset);
            thread::spawn(move || {
                // Each thread accesses the dataset through the Arc
                // If ThreadSafeDataset is not Sync, this will fail to compile
                let _dataset_ref = dataset_arc.as_ref();
                i
            })
        })
        .collect();

    for (i, handle) in handles.into_iter().enumerate() {
        let result = handle.join().expect("Thread panicked");
        assert_eq!(result, i, "Thread {} should complete successfully", i);
    }
}

/// EDGE-1: ThreadSafeDataset can be moved across thread boundaries with Arc
/// workspace-2tc.46.2: Implement Send and Sync for ThreadSafeDataset
///
/// This test combines both Send and Sync requirements: Arc<ThreadSafeDataset> can be cloned
/// and moved to multiple threads. Each clone can be moved (Send) and the shared data can be
/// accessed concurrently (Sync).
#[test]
fn test_thread_safe_dataset_arc_send_sync() {
    let path = fixture("roads.geojson");
    let ts_dataset = ThreadSafeDataset::open(path).expect("Failed to open thread-safe dataset");

    let shared_dataset = Arc::new(ts_dataset);
    let mut handles = vec![];

    // Spawn threads that each own their own Arc clone (tests Send of Arc)
    // and access the dataset concurrently (tests Sync of ThreadSafeDataset)
    for i in 0..3 {
        let dataset_arc = Arc::clone(&shared_dataset);
        let handle = thread::spawn(move || {
            // This move of dataset_arc tests Send
            let _ds = dataset_arc.as_ref();
            i * 2
        });
        handles.push(handle);
    }

    // Wait for all threads to complete
    let mut sum = 0;
    for (i, handle) in handles.into_iter().enumerate() {
        let result = handle.join().expect("Thread panicked");
        sum += result;
        // Expected: 0 + 2 + 4 = 6
        assert_eq!(result, i as i32 * 2, "Thread {} result mismatch", i);
    }
    assert_eq!(sum, 6, "Sum of all thread results should be 6");
}
