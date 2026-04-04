use delilah::model::book::Book;
use delilah::store::Store;
use chrono::NaiveDate;
use tempfile::TempDir;

fn make_test_book(title: &str, category: &str) -> Book {
    Book {
        title: title.to_string(),
        author: "Test Author".to_string(),
        isbn: None,
        pages: None,
        pub_year: None,
        genre: None,
        tags: vec![],
        enrichment: None,
        connections: vec![],
        notes: vec![],
        added: NaiveDate::from_ymd_opt(2026, 4, 2).unwrap(),
        category: category.to_string(),
    }
}

#[test]
fn test_save_book_creates_commit_in_git_repo() {
    let dir = TempDir::new().unwrap();
    delilah::git::GitRepo::init(dir.path(), None).unwrap();

    let store = Store::new(dir.path().to_path_buf());
    store.save_book("test-book", &make_test_book("Test Book", "testing")).unwrap();

    // Verify a commit was created
    let repo = git2::Repository::open(dir.path()).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    assert!(head.message().unwrap().contains("test-book"));
}

#[test]
fn test_delete_book_creates_commit_in_git_repo() {
    let dir = TempDir::new().unwrap();
    delilah::git::GitRepo::init(dir.path(), None).unwrap();

    let store = Store::new(dir.path().to_path_buf());
    store.save_book("doomed", &make_test_book("Doomed", "cat")).unwrap();
    store.delete_book("doomed").unwrap();

    let repo = git2::Repository::open(dir.path()).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    assert!(head.message().unwrap().contains("doomed"));
}

#[test]
fn test_save_profile_creates_commit_in_git_repo() {
    let dir = TempDir::new().unwrap();
    delilah::git::GitRepo::init(dir.path(), None).unwrap();

    let store = Store::new(dir.path().to_path_buf());
    let profile = delilah::model::profile::Profile {
        name: "Nathan".to_string(),
        background: "Engineer".to_string(),
        goals: vec![],
        reading_style: None,
        observations: vec![],
    };
    store.save_profile(&profile).unwrap();

    let repo = git2::Repository::open(dir.path()).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    assert!(head.message().unwrap().contains("profile"));
}

#[test]
fn test_store_works_without_git_repo() {
    let dir = TempDir::new().unwrap();
    // No git init — should work exactly as before
    let store = Store::new(dir.path().to_path_buf());
    store.save_book("test-book", &make_test_book("Test Book", "testing")).unwrap();

    let loaded = store.load_book("test-book").unwrap();
    assert_eq!(loaded.title, "Test Book");
}

#[test]
fn test_save_book_pushes_to_remote() {
    // Set up bare remote
    let bare_dir = TempDir::new().unwrap();
    git2::Repository::init_bare(bare_dir.path()).unwrap();

    // Set up local repo with remote
    let local_dir = TempDir::new().unwrap();
    let git_repo = delilah::git::GitRepo::init(
        local_dir.path(),
        Some(bare_dir.path().to_str().unwrap()),
    ).unwrap();

    // Need an initial commit + push to set up tracking
    std::fs::write(local_dir.path().join(".gitkeep"), "").unwrap();
    git_repo.stage_and_commit(&[".gitkeep"], "Initial commit").unwrap();
    git_repo.push().unwrap();

    // Now use Store with sync_timeout_secs = 0 (always sync)
    let store = Store::new_with_sync_timeout(local_dir.path().to_path_buf(), 0);
    store.save_book("test-book", &make_test_book("Test Book", "testing")).unwrap();

    // Clone elsewhere and verify the book arrived
    let verify_dir = TempDir::new().unwrap();
    delilah::git::GitRepo::clone(
        bare_dir.path().to_str().unwrap(),
        verify_dir.path(),
    ).unwrap();
    let verify_store = Store::new(verify_dir.path().to_path_buf());
    let book = verify_store.load_book("test-book").unwrap();
    assert_eq!(book.title, "Test Book");
}
