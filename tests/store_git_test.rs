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
