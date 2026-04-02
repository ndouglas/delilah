use assert_cmd::Command;
use tempfile::TempDir;

fn add_book(dir: &TempDir, title: &str) {
    Command::cargo_bin("delilah").unwrap()
        .args(["add", title, "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success();
}

#[test]
fn test_add_note_to_book() {
    let dir = TempDir::new().unwrap();
    add_book(&dir, "Test Book");

    Command::cargo_bin("delilah").unwrap()
        .args(["note", "test-book", "This was interesting", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success();

    Command::cargo_bin("delilah").unwrap()
        .args(["show", "test-book", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicates::str::contains("This was interesting"));
}

#[test]
fn test_connect_two_books() {
    let dir = TempDir::new().unwrap();
    add_book(&dir, "Book Alpha");
    add_book(&dir, "Book Beta");

    Command::cargo_bin("delilah").unwrap()
        .args([
            "connect", "book-alpha", "book-beta",
            "--relationship", "leads_into",
            "--reason", "Alpha introduces concepts Beta builds on",
            "--data-dir", dir.path().to_str().unwrap(),
        ])
        .assert()
        .success();

    Command::cargo_bin("delilah").unwrap()
        .args(["show", "book-alpha", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicates::str::contains("book-beta"))
        .stdout(predicates::str::contains("Alpha introduces concepts"));
}

#[test]
fn test_connect_nonexistent_target_fails() {
    let dir = TempDir::new().unwrap();
    add_book(&dir, "Book Alpha");

    Command::cargo_bin("delilah").unwrap()
        .args([
            "connect", "book-alpha", "nonexistent",
            "--relationship", "leads_into",
            "--reason", "test",
            "--data-dir", dir.path().to_str().unwrap(),
        ])
        .assert()
        .failure();
}
