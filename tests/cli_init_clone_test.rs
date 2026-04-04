use assert_cmd::Command;
use predicates::str::contains;
use tempfile::TempDir;

#[test]
fn test_init_creates_git_repo() {
    let dir = TempDir::new().unwrap();
    Command::cargo_bin("delilah")
        .unwrap()
        .args(["init", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(contains("Initialized"));

    assert!(dir.path().join(".git").exists());
}

#[test]
fn test_init_with_remote() {
    let dir = TempDir::new().unwrap();
    Command::cargo_bin("delilah")
        .unwrap()
        .args([
            "init",
            "--remote",
            "https://example.com/repo.git",
            "--data-dir",
            dir.path().to_str().unwrap(),
        ])
        .assert()
        .success();

    let repo = git2::Repository::open(dir.path()).unwrap();
    assert!(repo.find_remote("origin").is_ok());
}

#[test]
fn test_init_commits_existing_books() {
    let dir = TempDir::new().unwrap();

    // Add a book first (no git)
    Command::cargo_bin("delilah")
        .unwrap()
        .args([
            "add",
            "Test Book",
            "--data-dir",
            dir.path().to_str().unwrap(),
        ])
        .assert()
        .success();

    // Now init
    Command::cargo_bin("delilah")
        .unwrap()
        .args(["init", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Verify there's a commit with the book
    let repo = git2::Repository::open(dir.path()).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    assert!(head.message().unwrap().contains("Initial"));
}

#[test]
fn test_init_saves_data_dir_to_config() {
    let dir = TempDir::new().unwrap();
    let config_dir = TempDir::new().unwrap();
    let config_path = config_dir.path().join("config.yaml");

    Command::cargo_bin("delilah")
        .unwrap()
        .args([
            "init",
            "--data-dir",
            dir.path().to_str().unwrap(),
            "--config",
            config_path.to_str().unwrap(),
        ])
        .assert()
        .success();

    let contents = std::fs::read_to_string(&config_path).unwrap();
    assert!(contents.contains(dir.path().to_str().unwrap()));
}

#[test]
fn test_clone_repo() {
    // Set up a source repo with a book
    let source_dir = TempDir::new().unwrap();
    Command::cargo_bin("delilah")
        .unwrap()
        .args([
            "add",
            "Test Book",
            "--data-dir",
            source_dir.path().to_str().unwrap(),
        ])
        .assert()
        .success();
    Command::cargo_bin("delilah")
        .unwrap()
        .args(["init", "--data-dir", source_dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Clone it
    let clone_dir = TempDir::new().unwrap();
    let config_dir = TempDir::new().unwrap();
    let config_path = config_dir.path().join("config.yaml");

    Command::cargo_bin("delilah")
        .unwrap()
        .args([
            "clone",
            source_dir.path().to_str().unwrap(),
            "--data-dir",
            clone_dir.path().to_str().unwrap(),
            "--config",
            config_path.to_str().unwrap(),
        ])
        .assert()
        .success();

    // Verify the book exists in the clone
    Command::cargo_bin("delilah")
        .unwrap()
        .args(["list", "--data-dir", clone_dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(contains("Test Book"));
}
