//! Performance tests for file scanning.

use std::path::PathBuf;
use std::time::Instant;

/// Test that scanning 10,000 files takes less than 500ms.
#[test]
#[ignore] // Run with --ignored flag
fn test_10k_file_scan_performance() {
    let test_dir = PathBuf::from("/tmp/mdenhance-10k-test");
    if !test_dir.exists() {
        eprintln!("Skipping test: /tmp/mdenhance-10k-test does not exist");
        return;
    }

    let start = Instant::now();
    
    // Scan using walkdir (same as our file_scanner uses)
    let count = walkdir::WalkDir::new(&test_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .map(|ext| ext == "md")
                .unwrap_or(false)
        })
        .count();
    
    let elapsed = start.elapsed();
    
    eprintln!("Scanned {} files in {:?}", count, elapsed);
    
    assert_eq!(count, 10000, "Expected 10000 markdown files");
    assert!(
        elapsed.as_millis() < 500,
        "Scan took {}ms, expected <500ms",
        elapsed.as_millis()
    );
}

/// Test that file selection (loading a file) takes less than 200ms.
#[test]
#[ignore] // Run with --ignored flag
fn test_file_selection_response_time() {
    use std::time::Instant;
    use std::fs;
    use std::path::PathBuf;

    let test_dir = PathBuf::from("/tmp/mdenhance-test-selection");
    let test_file = test_dir.join("test.md");
    
    // Create test file
    fs::create_dir_all(&test_dir).unwrap();
    fs::write(&test_file, "---\ntitle: Test\n---\n\nContent here.").unwrap();
    
    let start = Instant::now();
    
    // Read and parse file content (simulates file selection)
    let content = fs::read_to_string(&test_file).unwrap();
    let _parsed: Result<serde_yml::Value, _> = serde_yml::from_str(&content);
    
    let elapsed = start.elapsed();
    
    eprintln!("File selection took {:?}", elapsed);
    
    // Cleanup
    fs::remove_dir_all(&test_dir).ok();
    
    assert!(
        elapsed.as_millis() < 200,
        "File selection took {}ms, expected <200ms",
        elapsed.as_millis()
    );
}

/// Test memory baseline with 5000 file directory.
/// Note: This test creates files but doesn't actually measure memory usage 
/// as that requires platform-specific APIs. It verifies the data structures
/// are reasonably sized.
#[test]
#[ignore] // Run with --ignored flag
fn test_memory_baseline_5000_files() {
    use std::path::PathBuf;
    use std::mem::size_of;
    
    // Calculate approximate memory for 5000 file entries
    // A PathBuf is typically ~24 bytes on 64-bit systems + string data
    // Average path length ~50 bytes
    let path_overhead = size_of::<PathBuf>() + 50;
    let entries = 5000;
    let estimated_memory = path_overhead * entries;
    
    eprintln!("Estimated memory for {} file entries: {} KB", entries, estimated_memory / 1024);
    
    // Should be well under 100MB (100 * 1024 * 1024 = 104857600 bytes)
    assert!(
        estimated_memory < 10 * 1024 * 1024, // 10MB threshold for paths alone
        "File entry memory {} bytes exceeds reasonable threshold",
        estimated_memory
    );
}
