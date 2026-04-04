use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "delilah",
    about = "Personal library manager and reading advisor"
)]
struct Cli {
    #[command(subcommand)]
    command: delilah::cli::Command,

    /// Path to data directory
    #[arg(long, global = true)]
    data_dir: Option<PathBuf>,

    /// Path to config file
    #[arg(long, global = true)]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let config_path = cli
        .config
        .as_deref()
        .map(|p| p.to_path_buf())
        .or_else(delilah::config::default_config_path);
    let config = delilah::config::Config::load_from(config_path.as_deref())?;
    let data_dir = delilah::config::resolve_data_dir(cli.data_dir.as_deref(), &config);

    // Handle Init and Clone before constructing Store/Cache
    match &cli.command {
        delilah::cli::Command::Init { remote } => {
            std::fs::create_dir_all(&data_dir)?;
            let repo = delilah::git::GitRepo::init(&data_dir, remote.as_deref())?;

            let entries = delilah::git::collect_existing_files(&data_dir)?;
            if !entries.is_empty() {
                let refs: Vec<&str> = entries.iter().map(|s| s.as_str()).collect();
                repo.stage_and_commit(&refs, "Initial commit")?;
            }

            let mut save_config = config.clone();
            save_config.data_dir = Some(data_dir.clone());
            if let Some(path) = &config_path {
                save_config.save_to(path)?;
            }

            println!("Initialized Git repository in {}", data_dir.display());
            if remote.is_some() {
                println!("Remote 'origin' configured.");
            }
            return Ok(());
        }
        delilah::cli::Command::Clone { url } => {
            delilah::git::GitRepo::clone(url, &data_dir)?;

            let mut save_config = config.clone();
            save_config.data_dir = Some(data_dir.clone());
            if let Some(path) = &config_path {
                save_config.save_to(path)?;
            }

            let store = delilah::store::Store::new(data_dir.clone());
            let cache = delilah::cache::Cache::new_memory()?;
            cache.rebuild(&store)?;
            let count = store.list_book_ids()?.len();
            println!("Cloned into {}", data_dir.display());
            println!("Cache rebuilt with {count} books");
            return Ok(());
        }
        _ => {}
    }

    let store = delilah::store::Store::new_with_sync_timeout(
        data_dir.clone(),
        config.git.sync_timeout_secs,
    );
    let cache = delilah::cache::Cache::new_memory()?;

    // Rebuild cache on startup if books exist
    if !store.list_book_ids()?.is_empty() {
        cache.rebuild(&store)?;
    }

    match cli.command {
        delilah::cli::Command::Add {
            title,
            author,
            category,
            genre,
        } => {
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
            println!("Added: {id}");
        }
        delilah::cli::Command::List { category, tag } => {
            let results = cache.list_books(category.as_deref(), tag.as_deref())?;
            if results.is_empty() {
                println!("No books found.");
            } else {
                for (id, title, author) in &results {
                    println!("{id:<30} {title:<30} {author}");
                }
            }
        }
        delilah::cli::Command::Show { id } => {
            let book = store.load_book(&id)?;
            println!("Title:    {}", book.title);
            println!("Author:   {}", book.author);
            println!("Category: {}", book.category);
            if let Some(genre) = &book.genre {
                println!("Genre:    {genre}");
            }
            if let Some(pages) = book.pages {
                println!("Pages:    {pages}");
            }
            if let Some(year) = book.pub_year {
                println!("Year:     {year}");
            }
            if !book.tags.is_empty() {
                println!("Tags:     {}", book.tags.join(", "));
            }
            if let Some(enrichment) = &book.enrichment {
                println!("\n--- Enrichment ---");
                if let Some(summary) = &enrichment.summary {
                    println!("Summary:        {summary}");
                }
                if let Some(why) = &enrichment.why_read {
                    println!("Why read:       {why}");
                }
                if let Some(value) = &enrichment.expected_value {
                    println!("Expected value: {value}");
                }
                if let Some(diff) = &enrichment.difficulty {
                    println!("Difficulty:     {diff}");
                }
                if let Some(hours) = enrichment.estimated_hours {
                    println!("Est. hours:     {hours}");
                }
            }
            if !book.connections.is_empty() {
                println!("\n--- Connections ---");
                for conn in &book.connections {
                    println!(
                        "  → {} ({:?}): {}",
                        conn.target, conn.relationship, conn.reason
                    );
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
            println!("Note added to {id}");
        }
        delilah::cli::Command::Connect {
            source,
            target,
            relationship,
            reason,
        } => {
            store.load_book(&target)?;

            let rel: delilah::model::book::RelationshipType = serde_yaml::from_str(&format!("\"{relationship}\""))
                .map_err(|_| anyhow::anyhow!(
                    "Invalid relationship type '{relationship}'. Must be one of: leads_into, prerequisite, complements, alternative, deepens"
                ))?;

            let mut book = store.load_book(&source)?;
            book.connections.push(delilah::model::book::Connection {
                target: target.clone(),
                relationship: rel,
                reason,
            });
            store.save_book(&source, &book)?;
            cache.rebuild(&store)?;
            println!("Connected {source} → {target}");
        }
        delilah::cli::Command::Import { file } => {
            let filename = file.file_name().and_then(|f| f.to_str()).unwrap_or("");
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
                    println!("Skipped (exists): {id}");
                    continue;
                }
                store.save_book(&id, book)?;
                added += 1;
            }
            cache.rebuild(&store)?;
            println!("Imported {added} books from {filename}");
        }
        delilah::cli::Command::Search { query } => {
            let results = cache.search(&query)?;
            if results.is_empty() {
                println!("No books matching '{query}'");
            } else {
                for (id, title, author) in &results {
                    println!("{id:<30} {title:<30} {author}");
                }
            }
        }
        delilah::cli::Command::Rebuild => {
            cache.rebuild(&store)?;
            let count = store.list_book_ids()?.len();
            println!("Cache rebuilt with {count} books");
        }
        delilah::cli::Command::Enrich { id, category, all } => {
            let api_key = std::env::var("ANTHROPIC_API_KEY")
                .map_err(|_| anyhow::anyhow!("ANTHROPIC_API_KEY environment variable not set"))?;
            let model = std::env::var("DELILAH_MODEL")
                .unwrap_or_else(|_| delilah::enrichment::DEFAULT_MODEL.to_string());

            let profile =
                store
                    .load_profile()
                    .unwrap_or_else(|_| delilah::model::profile::Profile {
                        name: "Reader".to_string(),
                        background: "A curious reader".to_string(),
                        goals: vec![],
                        reading_style: None,
                        observations: vec![],
                    });

            let book_ids: Vec<String> = if let Some(book_id) = id {
                vec![book_id]
            } else if all {
                store.list_book_ids()?
            } else if let Some(cat) = category {
                store
                    .load_all_books()?
                    .into_iter()
                    .filter(|(_, b)| b.category == cat)
                    .map(|(id, _)| id)
                    .collect()
            } else {
                anyhow::bail!("Specify a book ID, --all, or --category <name>");
            };

            for book_id in &book_ids {
                let book = match store.load_book(book_id) {
                    Ok(b) => b,
                    Err(e) => {
                        println!("✗ {book_id} ({e})");
                        continue;
                    }
                };

                let neighbors: Vec<(String, String)> = book
                    .connections
                    .iter()
                    .filter_map(|conn| {
                        store
                            .load_book(&conn.target)
                            .ok()
                            .map(|b| (conn.target.clone(), b.title))
                    })
                    .collect();

                let prompt =
                    delilah::enrichment::build_enrichment_prompt(&book, &profile, &neighbors);

                let response =
                    match delilah::enrichment::call_claude(&prompt, &api_key, &model).await {
                        Ok(r) => r,
                        Err(e) => {
                            println!("✗ {book_id} ({e})");
                            continue;
                        }
                    };

                let enrichment = match delilah::enrichment::parse_enrichment_response(&response) {
                    Ok(e) => e,
                    Err(e) => {
                        println!("✗ {book_id} ({e})");
                        continue;
                    }
                };

                let mut updated_book = book;
                updated_book.enrichment = Some(enrichment);

                match store.save_book(book_id, &updated_book) {
                    Ok(_) => println!("✓ {book_id}"),
                    Err(e) => println!("✗ {book_id} ({e})"),
                }
            }
        }
        delilah::cli::Command::Export { id, blog, bluesky } => {
            let book = store.load_book(&id)?;
            if blog {
                println!("{}", delilah::export::format_blog_post(&id, &book));
            } else if bluesky {
                println!("{}", delilah::export::format_bluesky_post(&book));
            } else {
                anyhow::bail!("Specify --blog or --bluesky");
            }
        }
        delilah::cli::Command::Report => {
            let books = store.load_all_books()?;
            println!("{}", delilah::export::format_report(&books));
        }
        delilah::cli::Command::Serve => {
            let store_arc = std::sync::Arc::new(store);
            let mcp_cache = delilah::cache::Cache::new_memory()?;
            if !store_arc.list_book_ids()?.is_empty() {
                mcp_cache.rebuild(&store_arc)?;
            }
            let server = delilah::mcp::DelilahServer::new(store_arc, mcp_cache);
            server.start().await?;
        }
        delilah::cli::Command::Profile => match store.load_profile() {
            Ok(profile) => {
                println!("Name:       {}", profile.name);
                println!("Background: {}", profile.background);
                if !profile.goals.is_empty() {
                    println!("Goals:");
                    for goal in &profile.goals {
                        println!("  - {goal}");
                    }
                }
                if let Some(style) = &profile.reading_style {
                    println!("Reading Style:");
                    if let Some(pref) = &style.preference {
                        println!("  Preference:     {pref}");
                    }
                    if let Some(len) = &style.session_length {
                        println!("  Session length: {len}");
                    }
                    if let Some(strength) = &style.strength {
                        println!("  Strength:       {strength}");
                    }
                    if let Some(weakness) = &style.weakness {
                        println!("  Weakness:       {weakness}");
                    }
                }
                if !profile.observations.is_empty() {
                    println!("Observations:");
                    for obs in &profile.observations {
                        println!("  - {obs}");
                    }
                }
            }
            Err(e) => {
                let profile_path = store.data_dir().join("profile.yaml");
                if profile_path.exists() {
                    eprintln!("Error loading profile: {e}");
                } else {
                    println!("No profile found. Create a profile.yaml in your data directory.");
                }
            }
        },
        // Already handled above with early return
        delilah::cli::Command::Init { .. } | delilah::cli::Command::Clone { .. } => {
            unreachable!("Init and Clone are handled before Store construction")
        }
    }

    Ok(())
}
