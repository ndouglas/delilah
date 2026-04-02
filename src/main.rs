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
            println!("Added: {}", id);
        }
    }

    Ok(())
}
