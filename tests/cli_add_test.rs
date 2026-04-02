use assert_cmd::Command;
use tempfile::TempDir;

#[test]
fn test_add_book_with_title_only() {
    let dir = TempDir::new().unwrap();
    let mut cmd = Command::cargo_bin("delilah").unwrap();
    cmd.args(["add", "Test Book", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicates::str::contains("Added: test-book"));

    let book_path = dir.path().join("books").join("test-book.yaml");
    assert!(book_path.exists());
}

#[test]
fn test_add_book_with_author() {
    let dir = TempDir::new().unwrap();
    let mut cmd = Command::cargo_bin("delilah").unwrap();
    cmd.args([
        "add", "Test Book",
        "--author", "Jane Doe",
        "--data-dir", dir.path().to_str().unwrap(),
    ])
    .assert()
    .success();

    let contents = std::fs::read_to_string(
        dir.path().join("books").join("test-book.yaml")
    ).unwrap();
    assert!(contents.contains("Jane Doe"));
}

#[test]
fn test_add_book_with_category() {
    let dir = TempDir::new().unwrap();
    let mut cmd = Command::cargo_bin("delilah").unwrap();
    cmd.args([
        "add", "Test Book",
        "--category", "system_design",
        "--data-dir", dir.path().to_str().unwrap(),
    ])
    .assert()
    .success();

    let contents = std::fs::read_to_string(
        dir.path().join("books").join("test-book.yaml")
    ).unwrap();
    assert!(contents.contains("system_design"));
}

#[test]
fn test_add_generates_slug_from_title() {
    let dir = TempDir::new().unwrap();
    let mut cmd = Command::cargo_bin("delilah").unwrap();
    cmd.args([
        "add", "The Art of Game Design",
        "--data-dir", dir.path().to_str().unwrap(),
    ])
    .assert()
    .success();

    let book_path = dir.path().join("books").join("the-art-of-game-design.yaml");
    assert!(book_path.exists());
}
