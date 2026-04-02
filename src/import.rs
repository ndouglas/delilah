use crate::model::book::Book;
use anyhow::Result;
use chrono::Local;

pub fn parse_books_markdown(content: &str, category: &str) -> Result<Vec<Book>> {
    let today = Local::now().date_naive();
    let mut books = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("- *") {
            continue;
        }

        let without_prefix = trimmed.trim_start_matches("- ");
        let (title, author) = parse_title_author(without_prefix);

        books.push(Book {
            title,
            author,
            isbn: None,
            pages: None,
            pub_year: None,
            genre: None,
            tags: vec![],
            enrichment: None,
            connections: vec![],
            notes: vec![],
            added: today,
            category: category.to_string(),
        });
    }

    Ok(books)
}

fn parse_title_author(s: &str) -> (String, String) {
    let s = s.trim();

    if let Some(rest) = s.strip_prefix('*') {
        if let Some(end_idx) = rest.find('*') {
            let title = rest[..end_idx].to_string();
            let after = rest[end_idx + 1..].trim();

            let author = if let Some(author_str) = after.strip_prefix(", by ") {
                author_str.trim().to_string()
            } else {
                "Unknown".to_string()
            };

            return (title, author);
        }
    }

    (s.to_string(), "Unknown".to_string())
}

pub fn category_from_filename(filename: &str) -> Option<String> {
    let stem = filename.strip_suffix(".md")?;
    let category = stem.strip_prefix("books.")?;
    Some(category.to_string())
}
