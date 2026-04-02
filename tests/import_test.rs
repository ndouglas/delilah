use delilah::import::parse_books_markdown;

#[test]
fn test_parse_markdown_titles_only() {
    let content = r#"# System Design
- *Designing Data-Intensive Applications*
- *Domain-Driven Design*
"#;
    let books = parse_books_markdown(content, "system_design").unwrap();
    assert_eq!(books.len(), 2);
    assert_eq!(books[0].title, "Designing Data-Intensive Applications");
    assert_eq!(books[0].author, "Unknown");
    assert_eq!(books[0].category, "system_design");
    assert_eq!(books[1].title, "Domain-Driven Design");
}

#[test]
fn test_parse_markdown_with_authors() {
    let content = r#"# Complexity Science
- *Complexity: A Guided Tour*, by Melanie Mitchell
- *Chaos*
"#;
    let books = parse_books_markdown(content, "complexity").unwrap();
    assert_eq!(books.len(), 2);
    assert_eq!(books[0].title, "Complexity: A Guided Tour");
    assert_eq!(books[0].author, "Melanie Mitchell");
    assert_eq!(books[1].title, "Chaos");
    assert_eq!(books[1].author, "Unknown");
}

#[test]
fn test_parse_markdown_empty_file() {
    let content = "# Empty Category\n";
    let books = parse_books_markdown(content, "empty").unwrap();
    assert!(books.is_empty());
}

#[test]
fn test_category_extracted_from_filename() {
    let category = delilah::import::category_from_filename("books.system_design.md");
    assert_eq!(category, Some("system_design".to_string()));
}

#[test]
fn test_category_from_non_matching_filename() {
    let category = delilah::import::category_from_filename("README.md");
    assert_eq!(category, None);
}
