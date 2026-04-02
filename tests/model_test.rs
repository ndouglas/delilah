use delilah::model::book::{Book, Connection, Enrichment, Note, RelationshipType};
use chrono::NaiveDate;

#[test]
fn test_deserialize_minimal_book() {
    let yaml = r#"
title: "Test Book"
author: "Test Author"
added: 2026-04-02
category: testing
"#;
    let book: Book = serde_yaml::from_str(yaml).unwrap();
    assert_eq!(book.title, "Test Book");
    assert_eq!(book.author, "Test Author");
    assert_eq!(book.added, NaiveDate::from_ymd_opt(2026, 4, 2).unwrap());
    assert_eq!(book.category, "testing");
    assert!(book.isbn.is_none());
    assert!(book.enrichment.is_none());
    assert!(book.connections.is_empty());
    assert!(book.notes.is_empty());
}

#[test]
fn test_deserialize_full_book() {
    let yaml = r#"
title: "Structure and Interpretation of Computer Programs"
author: "Harold Abelson, Gerald Jay Sussman"
isbn: "9780262510875"
pages: 657
pub_year: 1996
genre: "Computer Science"
tags:
  - programming
  - fundamentals
enrichment:
  summary: "A foundational text on computational thinking"
  why_read: "Bridges systems thinking with programming"
  expected_value: "Deep understanding of abstraction"
  difficulty: challenging
  estimated_hours: 80
connections:
  - target: crafting-interpreters
    relationship: leads_into
    reason: "SICP gives theory, CI gives practice"
notes:
  - text: "Chapter 1 was mind-blowing"
    date: 2026-04-01
added: 2026-04-02
category: system_design
"#;
    let book: Book = serde_yaml::from_str(yaml).unwrap();
    assert_eq!(book.title, "Structure and Interpretation of Computer Programs");
    assert_eq!(book.pages, Some(657));
    assert_eq!(book.tags, vec!["programming", "fundamentals"]);
    let enrichment = book.enrichment.unwrap();
    assert_eq!(enrichment.difficulty, Some("challenging".to_string()));
    assert_eq!(enrichment.estimated_hours, Some(80));
    assert_eq!(book.connections.len(), 1);
    assert_eq!(book.connections[0].relationship, RelationshipType::LeadsInto);
    assert_eq!(book.notes.len(), 1);
    assert_eq!(book.notes[0].text, "Chapter 1 was mind-blowing");
}

#[test]
fn test_serialize_book_roundtrip() {
    let book = Book {
        title: "Test Book".to_string(),
        author: "Test Author".to_string(),
        isbn: None,
        pages: Some(200),
        pub_year: Some(2025),
        genre: Some("Fiction".to_string()),
        tags: vec!["test".to_string()],
        enrichment: None,
        connections: vec![],
        notes: vec![],
        added: NaiveDate::from_ymd_opt(2026, 4, 2).unwrap(),
        category: "testing".to_string(),
    };
    let yaml = serde_yaml::to_string(&book).unwrap();
    let roundtripped: Book = serde_yaml::from_str(&yaml).unwrap();
    assert_eq!(roundtripped.title, book.title);
    assert_eq!(roundtripped.pages, book.pages);
}

#[test]
fn test_relationship_type_deserialization() {
    let yaml = r#"
target: other-book
relationship: prerequisite
reason: "Must read first"
"#;
    let conn: Connection = serde_yaml::from_str(yaml).unwrap();
    assert_eq!(conn.relationship, RelationshipType::Prerequisite);
}
