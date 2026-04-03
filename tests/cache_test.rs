use delilah::cache::Cache;
use delilah::model::book::{Book, Connection, RelationshipType};
use delilah::store::Store;
use chrono::NaiveDate;
use tempfile::TempDir;

fn make_book(title: &str, category: &str) -> Book {
    Book {
        title: title.to_string(),
        author: "Author".to_string(),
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
fn test_rebuild_from_store() {
    let dir = TempDir::new().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    store.save_book("book-a", &make_book("Book A", "testing")).unwrap();
    store.save_book("book-b", &make_book("Book B", "testing")).unwrap();

    let cache = Cache::new_memory().unwrap();
    cache.rebuild(&store).unwrap();

    let results = cache.list_books(None, None).unwrap();
    assert_eq!(results.len(), 2);
}

#[test]
fn test_filter_by_category() {
    let dir = TempDir::new().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    store.save_book("rust-book", &make_book("Rust Book", "languages")).unwrap();
    store.save_book("design-book", &make_book("Design Book", "system_design")).unwrap();

    let cache = Cache::new_memory().unwrap();
    cache.rebuild(&store).unwrap();

    let results = cache.list_books(Some("languages"), None).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].1, "Rust Book");
}

#[test]
fn test_search_books() {
    let dir = TempDir::new().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    store.save_book("rust-book", &make_book("Programming Rust", "languages")).unwrap();
    store.save_book("go-book", &make_book("The Go Programming Language", "languages")).unwrap();

    let cache = Cache::new_memory().unwrap();
    cache.rebuild(&store).unwrap();

    let results = cache.search("Rust").unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].1, "Programming Rust");
}

#[test]
fn test_graph_neighbors() {
    let dir = TempDir::new().unwrap();
    let store = Store::new(dir.path().to_path_buf());

    let mut book_a = make_book("Book A", "testing");
    book_a.connections.push(Connection {
        target: "book-b".to_string(),
        relationship: RelationshipType::LeadsInto,
        reason: "A leads to B".to_string(),
    });
    store.save_book("book-a", &book_a).unwrap();
    store.save_book("book-b", &make_book("Book B", "testing")).unwrap();

    let cache = Cache::new_memory().unwrap();
    cache.rebuild(&store).unwrap();

    let neighbors = cache.get_neighbors("book-a").unwrap();
    assert_eq!(neighbors.len(), 1);
    assert_eq!(neighbors[0].0, "book-b");
}
