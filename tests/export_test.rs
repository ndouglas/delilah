use delilah::export::{format_blog_post, format_bluesky_post, format_report};
use delilah::model::book::{Book, Enrichment, Note, Connection, RelationshipType};
use chrono::NaiveDate;

fn make_enriched_book() -> Book {
    Book {
        title: "Designing Data-Intensive Applications".to_string(),
        author: "Martin Kleppmann".to_string(),
        isbn: Some("9781449373320".to_string()),
        pages: Some(616),
        pub_year: Some(2017),
        genre: Some("Computer Science".to_string()),
        tags: vec!["distributed-systems".to_string(), "databases".to_string()],
        enrichment: Some(Enrichment {
            summary: Some("A comprehensive guide to data systems".to_string()),
            why_read: Some("Directly relevant to your system design goals".to_string()),
            expected_value: Some("Deep understanding of distributed data".to_string()),
            difficulty: Some("challenging".to_string()),
            estimated_hours: Some(60),
        }),
        connections: vec![Connection {
            target: "microservices-patterns".to_string(),
            relationship: RelationshipType::LeadsInto,
            reason: "Builds foundation for microservices".to_string(),
        }],
        notes: vec![Note {
            text: "Chapter 5 on replication was excellent".to_string(),
            date: NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(),
        }],
        added: NaiveDate::from_ymd_opt(2026, 4, 2).unwrap(),
        category: "system_design".to_string(),
    }
}

#[test]
fn test_format_blog_post_contains_frontmatter() {
    let book = make_enriched_book();
    let post = format_blog_post("ddia", &book);
    assert!(post.starts_with("---\n"));
    assert!(post.contains("title:"));
    assert!(post.contains("Designing Data-Intensive Applications"));
    assert!(post.contains("Martin Kleppmann"));
}

#[test]
fn test_format_blog_post_contains_enrichment() {
    let book = make_enriched_book();
    let post = format_blog_post("ddia", &book);
    assert!(post.contains("comprehensive guide"));
    assert!(post.contains("system design goals"));
}

#[test]
fn test_format_bluesky_post_within_limit() {
    let book = make_enriched_book();
    let post = format_bluesky_post(&book);
    assert!(post.len() <= 300, "Post is {} chars, exceeds 300", post.len());
    assert!(post.contains("Designing Data-Intensive Applications"));
}

#[test]
fn test_format_report() {
    let books = vec![
        ("book-a".to_string(), make_enriched_book()),
    ];
    let report = format_report(&books);
    assert!(report.contains("1")); // total count
    assert!(report.contains("system_design"));
}
