use office_minions::watcher::spawn_watcher;
use std::fs;
use std::io::Write;
use std::time::Duration;
use tempfile::tempdir;

#[test]
fn test_spawn_watcher_returns_ok() {
    let dir = tempdir().expect("failed to create temp dir");
    let result = spawn_watcher(dir.path());
    assert!(result.is_ok(), "spawn_watcher should succeed on a valid directory");
}

#[test]
fn test_watcher_detects_new_jsonl() {
    let dir = tempdir().expect("failed to create temp dir");
    let (_guard, rx) = spawn_watcher(dir.path()).expect("spawn_watcher failed");

    // Give watcher a moment to register before creating file
    std::thread::sleep(Duration::from_millis(100));

    let jsonl_path = dir.path().join("session.jsonl");
    fs::write(&jsonl_path, r#"{"type":"user","message":"hello"}"#)
        .expect("failed to write .jsonl file");

    // Allow time for filesystem event to propagate
    match rx.recv_timeout(Duration::from_secs(3)) {
        Ok(received_path) => {
            assert_eq!(
                received_path.extension().and_then(|e| e.to_str()),
                Some("jsonl"),
                "received path should have .jsonl extension"
            );
        }
        Err(_) => panic!("expected a filesystem event for .jsonl file creation but timed out"),
    }
}

#[test]
fn test_watcher_ignores_non_jsonl() {
    let dir = tempdir().expect("failed to create temp dir");
    let (_guard, rx) = spawn_watcher(dir.path()).expect("spawn_watcher failed");

    // Give watcher a moment to register before creating file
    std::thread::sleep(Duration::from_millis(100));

    let txt_path = dir.path().join("notes.txt");
    fs::write(&txt_path, "some text content").expect("failed to write .txt file");

    // Should receive NO event for a non-.jsonl file
    match rx.recv_timeout(Duration::from_millis(800)) {
        Ok(received_path) => panic!(
            "expected no event for non-jsonl file but got: {:?}",
            received_path
        ),
        Err(_) => {
            // Timeout is expected — no event for .txt files
        }
    }
}

#[test]
fn test_watcher_detects_append() {
    let dir = tempdir().expect("failed to create temp dir");
    let jsonl_path = dir.path().join("session.jsonl");

    // Create the file first
    fs::write(&jsonl_path, r#"{"type":"user","message":"hello"}"#)
        .expect("failed to create initial .jsonl file");

    // Give watcher a moment to register before creating file
    std::thread::sleep(Duration::from_millis(100));

    let (_guard, rx) = spawn_watcher(dir.path()).expect("spawn_watcher failed");

    // Give watcher a moment to register the existing file before modifying
    std::thread::sleep(Duration::from_millis(100));

    // Append to the file
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(&jsonl_path)
        .expect("failed to open .jsonl file for append");
    writeln!(file, r#"{{"type":"assistant","message":"response"}}"#)
        .expect("failed to append to .jsonl file");
    drop(file);

    // Should receive an event for the modification
    match rx.recv_timeout(Duration::from_secs(3)) {
        Ok(received_path) => {
            assert_eq!(
                received_path.extension().and_then(|e| e.to_str()),
                Some("jsonl"),
                "received path should have .jsonl extension"
            );
        }
        Err(_) => panic!("expected a filesystem event for .jsonl file append but timed out"),
    }
}
