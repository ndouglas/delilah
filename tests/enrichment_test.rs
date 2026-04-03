use delilah::enrichment::{build_enrichment_prompt, parse_enrichment_response};
use delilah::model::book::Book;
use delilah::model::profile::Profile;
use chrono::NaiveDate;

fn make_test_book() -> Book {
    Book {
        title: "Designing Data-Intensive Applications".to_string(),
        author: "Martin Kleppmann".to_string(),
        isbn: None,
        pages: None,
        pub_year: None,
        genre: None,
        tags: vec![],
        enrichment: None,
        connections: vec![],
        notes: vec![],
        added: NaiveDate::from_ymd_opt(2026, 4, 2).unwrap(),
        category: "system_design".to_string(),
    }
}

fn make_test_profile() -> Profile {
    Profile {
        name: "Nathan".to_string(),
        background: "Senior software engineer".to_string(),
        goals: vec!["Learn system design".to_string()],
        reading_style: None,
        observations: vec![],
    }
}

#[test]
fn test_build_enrichment_prompt_includes_book_title() {
    let prompt = build_enrichment_prompt(&make_test_book(), &make_test_profile(), &[]);
    assert!(prompt.contains("Designing Data-Intensive Applications"));
    assert!(prompt.contains("Nathan"));
}

#[test]
fn test_build_enrichment_prompt_includes_neighbors() {
    let neighbors = vec![
        ("microservices-patterns".to_string(), "Microservices Patterns".to_string()),
    ];
    let prompt = build_enrichment_prompt(&make_test_book(), &make_test_profile(), &neighbors);
    assert!(prompt.contains("Microservices Patterns"));
}

#[test]
fn test_parse_enrichment_response() {
    let json = r#"{
        "summary": "A comprehensive guide to data systems",
        "why_read": "Directly relevant to your system design goals",
        "expected_value": "Deep understanding of distributed data",
        "difficulty": "challenging",
        "estimated_hours": 60
    }"#;
    let enrichment = parse_enrichment_response(json).unwrap();
    assert_eq!(enrichment.summary, Some("A comprehensive guide to data systems".to_string()));
    assert_eq!(enrichment.difficulty, Some("challenging".to_string()));
    assert_eq!(enrichment.estimated_hours, Some(60));
}

#[test]
fn test_parse_enrichment_response_partial() {
    let json = r#"{
        "summary": "A guide",
        "why_read": "Relevant"
    }"#;
    let enrichment = parse_enrichment_response(json).unwrap();
    assert_eq!(enrichment.summary, Some("A guide".to_string()));
    assert!(enrichment.difficulty.is_none());
    assert!(enrichment.estimated_hours.is_none());
}
