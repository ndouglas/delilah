use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "delilah", about = "Personal library manager and reading advisor")]
struct Cli {
    #[command(subcommand)]
    command: delilah::cli::Command,

    /// Path to data directory
    #[arg(long, global = true)]
    data_dir: Option<PathBuf>,
}

fn default_data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("delilah")
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let data_dir = cli.data_dir.unwrap_or_else(default_data_dir);
    let store = delilah::store::Store::new(data_dir);
    let cache = delilah::cache::Cache::new_memory()?;

    // Rebuild cache on startup if books exist
    if !store.list_book_ids()?.is_empty() {
        cache.rebuild(&store)?;
    }

    match cli.command {
        delilah::cli::Command::Add { title, author, category, genre } => {
            let id = delilah::cli::slugify(&title);
            let book = delilah::model::book::Book {
                title,
                author: author.unwrap_or_else(|| "Unknown".to_string()),
                isbn: None,
                pages: None,
                pub_year: None,
                genre,
                tags: vec![],
                enrichment: None,
                connections: vec![],
                notes: vec![],
                added: chrono::Local::now().date_naive(),
                category: category.unwrap_or_else(|| "uncategorized".to_string()),
            };
            store.save_book(&id, &book)?;
            cache.rebuild(&store)?;
            println!("Added: {}", id);
        }
        delilah::cli::Command::List { category, tag } => {
            let results = cache.list_books(
                category.as_deref(),
                tag.as_deref(),
            )?;
            if results.is_empty() {
                println!("No books found.");
            } else {
                for (id, title, author) in &results {
                    println!("{:<30} {:<30} {}", id, title, author);
                }
            }
        }
        delilah::cli::Command::Show { id } => {
            let book = store.load_book(&id)?;
            println!("Title:    {}", book.title);
            println!("Author:   {}", book.author);
            println!("Category: {}", book.category);
            if let Some(genre) = &book.genre {
                println!("Genre:    {}", genre);
            }
            if let Some(pages) = book.pages {
                println!("Pages:    {}", pages);
            }
            if let Some(year) = book.pub_year {
                println!("Year:     {}", year);
            }
            if !book.tags.is_empty() {
                println!("Tags:     {}", book.tags.join(", "));
            }
            if let Some(enrichment) = &book.enrichment {
                println!("\n--- Enrichment ---");
                if let Some(summary) = &enrichment.summary {
                    println!("Summary:        {}", summary);
                }
                if let Some(why) = &enrichment.why_read {
                    println!("Why read:       {}", why);
                }
                if let Some(value) = &enrichment.expected_value {
                    println!("Expected value: {}", value);
                }
                if let Some(diff) = &enrichment.difficulty {
                    println!("Difficulty:     {}", diff);
                }
                if let Some(hours) = enrichment.estimated_hours {
                    println!("Est. hours:     {}", hours);
                }
            }
            if !book.connections.is_empty() {
                println!("\n--- Connections ---");
                for conn in &book.connections {
                    println!("  → {} ({:?}): {}", conn.target, conn.relationship, conn.reason);
                }
            }
            if !book.notes.is_empty() {
                println!("\n--- Notes ---");
                for note in &book.notes {
                    println!("  [{}] {}", note.date, note.text);
                }
            }
        }
        delilah::cli::Command::Note { id, text } => {
            let mut book = store.load_book(&id)?;
            book.notes.push(delilah::model::book::Note {
                text,
                date: chrono::Local::now().date_naive(),
            });
            store.save_book(&id, &book)?;
            println!("Note added to {}", id);
        }
        delilah::cli::Command::Connect { source, target, relationship, reason } => {
            store.load_book(&target)?;

            let rel: delilah::model::book::RelationshipType = serde_yaml::from_str(&format!("\"{}\"", relationship))
                .map_err(|_| anyhow::anyhow!(
                    "Invalid relationship type '{}'. Must be one of: leads_into, prerequisite, complements, alternative, deepens",
                    relationship
                ))?;

            let mut book = store.load_book(&source)?;
            book.connections.push(delilah::model::book::Connection {
                target: target.clone(),
                relationship: rel,
                reason,
            });
            store.save_book(&source, &book)?;
            cache.rebuild(&store)?;
            println!("Connected {} → {}", source, target);
        }
        delilah::cli::Command::Import { file } => {
            let filename = file.file_name()
                .and_then(|f| f.to_str())
                .unwrap_or("");
            let contents = std::fs::read_to_string(&file)?;

            if filename.ends_with(".csv") {
                anyhow::bail!("Goodreads CSV import not yet implemented");
            }

            let category = delilah::import::category_from_filename(filename)
                .unwrap_or_else(|| "uncategorized".to_string());
            let books = delilah::import::parse_books_markdown(&contents, &category)?;

            let mut added = 0;
            for book in &books {
                let id = delilah::cli::slugify(&book.title);
                if store.load_book(&id).is_ok() {
                    println!("Skipped (exists): {}", id);
                    continue;
                }
                store.save_book(&id, book)?;
                added += 1;
            }
            cache.rebuild(&store)?;
            println!("Imported {} books from {}", added, filename);
        }
        delilah::cli::Command::Search { query } => {
            let results = cache.search(&query)?;
            if results.is_empty() {
                println!("No books matching '{}'", query);
            } else {
                for (id, title, author) in &results {
                    println!("{:<30} {:<30} {}", id, title, author);
                }
            }
        }
        delilah::cli::Command::Rebuild => {
            cache.rebuild(&store)?;
            let count = store.list_book_ids()?.len();
            println!("Cache rebuilt with {} books", count);
        }
    }

    Ok(())
}
