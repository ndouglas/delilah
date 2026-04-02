use delilah::model::book::Book;
use delilah::model::profile::Profile;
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
fn test_save_and_load_book() {
    let dir = TempDir::new().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    let book = make_test_book("Test Book", "testing");

    store.save_book("test-book", &book).unwrap();
    let loaded = store.load_book("test-book").unwrap();
    assert_eq!(loaded.title, "Test Book");
}

#[test]
fn test_list_book_ids() {
    let dir = TempDir::new().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    store.save_book("book-a", &make_test_book("A", "cat")).unwrap();
    store.save_book("book-b", &make_test_book("B", "cat")).unwrap();

    let mut ids = store.list_book_ids().unwrap();
    ids.sort();
    assert_eq!(ids, vec!["book-a", "book-b"]);
}

#[test]
fn test_load_all_books() {
    let dir = TempDir::new().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    store.save_book("book-a", &make_test_book("A", "cat")).unwrap();
    store.save_book("book-b", &make_test_book("B", "cat")).unwrap();

    let books = store.load_all_books().unwrap();
    assert_eq!(books.len(), 2);
}

#[test]
fn test_load_nonexistent_book_returns_error() {
    let dir = TempDir::new().unwrap();
    let store = Store::new(dir.path().to_path_buf());

    let result = store.load_book("nonexistent");
    assert!(result.is_err());
}

#[test]
fn test_save_and_load_profile() {
    let dir = TempDir::new().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    let profile = Profile {
        name: "Nathan".to_string(),
        background: "Engineer".to_string(),
        goals: vec!["Learn ML".to_string()],
        reading_style: None,
        observations: vec![],
    };

    store.save_profile(&profile).unwrap();
    let loaded = store.load_profile().unwrap();
    assert_eq!(loaded.name, "Nathan");
    assert_eq!(loaded.goals, vec!["Learn ML"]);
}

#[test]
fn test_delete_book() {
    let dir = TempDir::new().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    store.save_book("doomed", &make_test_book("Doomed", "cat")).unwrap();

    store.delete_book("doomed").unwrap();
    assert!(store.load_book("doomed").is_err());
}
