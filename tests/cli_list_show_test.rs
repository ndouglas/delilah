use assert_cmd::Command;
use predicates::prelude::PredicateBooleanExt;
use tempfile::TempDir;

fn add_book(dir: &TempDir, title: &str, category: &str) {
    Command::cargo_bin("delilah").unwrap()
        .args(["add", title, "--category", category, "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success();
}

#[test]
fn test_list_books() {
    let dir = TempDir::new().unwrap();
    add_book(&dir, "Book Alpha", "testing");
    add_book(&dir, "Book Beta", "testing");

    let mut cmd = Command::cargo_bin("delilah").unwrap();
    cmd.args(["list", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicates::str::contains("Book Alpha"))
        .stdout(predicates::str::contains("Book Beta"));
}

#[test]
fn test_list_books_by_category() {
    let dir = TempDir::new().unwrap();
    add_book(&dir, "Rust Book", "languages");
    add_book(&dir, "Design Book", "system_design");

    let mut cmd = Command::cargo_bin("delilah").unwrap();
    cmd.args(["list", "--category", "languages", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicates::str::contains("Rust Book"))
        .stdout(predicates::str::contains("Design Book").not());
}

#[test]
fn test_show_book() {
    let dir = TempDir::new().unwrap();
    add_book(&dir, "Test Book", "testing");

    let mut cmd = Command::cargo_bin("delilah").unwrap();
    cmd.args(["show", "test-book", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicates::str::contains("Test Book"))
        .stdout(predicates::str::contains("Unknown")); // default author
}

#[test]
fn test_show_nonexistent_book() {
    let dir = TempDir::new().unwrap();

    let mut cmd = Command::cargo_bin("delilah").unwrap();
    cmd.args(["show", "nonexistent", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .failure();
}

#[test]
fn test_list_empty_library() {
    let dir = TempDir::new().unwrap();

    let mut cmd = Command::cargo_bin("delilah").unwrap();
    cmd.args(["list", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicates::str::contains("No books"));
}
