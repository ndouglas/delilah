use crate::model::book::Book;

pub fn format_blog_post(id: &str, book: &Book) -> String {
    let _ = id; // id available for future use (e.g., canonical URL)
    let mut post = String::new();

    // Hugo frontmatter
    post.push_str("---\n");
    post.push_str(&format!("title: \"{}\"\n", book.title));
    post.push_str(&format!("author: \"{}\"\n", book.author));
    post.push_str(&format!("date: {}\n", book.added));
    if !book.tags.is_empty() {
        post.push_str("tags:\n");
        for tag in &book.tags {
            post.push_str(&format!("  - \"{}\"\n", tag));
        }
    }
    post.push_str(&format!("category: \"{}\"\n", book.category));
    post.push_str("---\n\n");

    // Body
    post.push_str(&format!("# {}\n\n", book.title));
    post.push_str(&format!("*By {}*\n\n", book.author));

    if let Some(enrichment) = &book.enrichment {
        if let Some(summary) = &enrichment.summary {
            post.push_str(&format!("## Summary\n\n{}\n\n", summary));
        }
        if let Some(why) = &enrichment.why_read {
            post.push_str(&format!("## Why Read This\n\n{}\n\n", why));
        }
        if let Some(value) = &enrichment.expected_value {
            post.push_str(&format!("## What You'll Gain\n\n{}\n\n", value));
        }
    }

    if !book.connections.is_empty() {
        post.push_str("## Related Books\n\n");
        for conn in &book.connections {
            post.push_str(&format!(
                "- **{}** ({:?}): {}\n",
                conn.target, conn.relationship, conn.reason
            ));
        }
        post.push('\n');
    }

    if !book.notes.is_empty() {
        post.push_str("## Notes\n\n");
        for note in &book.notes {
            post.push_str(&format!("- [{}] {}\n", note.date, note.text));
        }
    }

    post
}

pub fn format_bluesky_post(book: &Book) -> String {
    let why = book
        .enrichment
        .as_ref()
        .and_then(|e| e.why_read.as_deref())
        .unwrap_or("An interesting read.");

    let tags = if !book.tags.is_empty() {
        format!(" #{}", book.tags.first().unwrap())
    } else {
        String::new()
    };

    let draft = format!(
        "📚 {} by {} — {}{}",
        book.title, book.author, why, tags
    );

    if draft.len() <= 300 {
        draft
    } else {
        let prefix = format!("📚 {} by {} — ", book.title, book.author);
        let remaining = 297usize.saturating_sub(prefix.len());
        // Find a valid UTF-8 char boundary at or before `remaining` bytes
        let truncate_at = (0..=remaining.min(why.len()))
            .rev()
            .find(|&i| why.is_char_boundary(i))
            .unwrap_or(0);
        format!("{}{}...", prefix, &why[..truncate_at])
    }
}

pub fn format_report(books: &[(String, Book)]) -> String {
    let mut report = String::new();
    report.push_str(&format!("Total books: {}\n\n", books.len()));

    let mut categories: std::collections::HashMap<&str, usize> =
        std::collections::HashMap::new();
    let mut enriched = 0usize;
    let mut connected = 0usize;

    for (_, book) in books {
        *categories.entry(&book.category).or_default() += 1;
        if book.enrichment.is_some() {
            enriched += 1;
        }
        if !book.connections.is_empty() {
            connected += 1;
        }
    }

    report.push_str("By category:\n");
    let mut cats: Vec<_> = categories.into_iter().collect();
    cats.sort_by(|a, b| b.1.cmp(&a.1));
    for (cat, count) in &cats {
        report.push_str(&format!("  {:<30} {}\n", cat, count));
    }

    report.push_str(&format!("\nEnriched: {}/{}\n", enriched, books.len()));
    report.push_str(&format!(
        "With connections: {}/{}\n",
        connected,
        books.len()
    ));

    report
}
