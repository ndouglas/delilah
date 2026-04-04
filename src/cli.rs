use clap::Subcommand;

#[derive(Subcommand)]
pub enum Command {
    /// Add a new book to the library
    Add {
        /// Book title
        title: String,
        /// Author name(s)
        #[arg(long)]
        author: Option<String>,
        /// Category (e.g., system_design, game_design)
        #[arg(long)]
        category: Option<String>,
        /// Genre
        #[arg(long)]
        genre: Option<String>,
    },
    /// List books in the library
    List {
        /// Filter by category
        #[arg(long)]
        category: Option<String>,
        /// Filter by tag
        #[arg(long)]
        tag: Option<String>,
    },
    /// Show details for a specific book
    Show {
        /// Book ID (filename stem)
        id: String,
    },
    /// Add a note to a book
    Note {
        /// Book ID
        id: String,
        /// Note text
        text: String,
    },
    /// Import books from a markdown file or Goodreads CSV
    Import {
        /// Path to file to import
        file: std::path::PathBuf,
    },
    /// Connect two books with a relationship
    Connect {
        /// Source book ID
        source: String,
        /// Target book ID
        target: String,
        /// Relationship type (leads_into, prerequisite, complements, alternative, deepens)
        #[arg(long)]
        relationship: String,
        /// Reason for the connection
        #[arg(long)]
        reason: String,
    },
    /// Rebuild the SQLite cache from YAML files
    Rebuild,
    /// Search books by text
    Search {
        /// Search query
        query: String,
    },
    /// Enrich a book with LLM-generated metadata
    Enrich {
        /// Book ID to enrich (omit for --all or --category)
        id: Option<String>,
        /// Enrich all books in a category
        #[arg(long)]
        category: Option<String>,
        /// Enrich all books
        #[arg(long)]
        all: bool,
    },
    /// Export a book as blog post or social media content
    Export {
        /// Book ID
        id: String,
        /// Export as Hugo blog post
        #[arg(long)]
        blog: bool,
        /// Export as BlueSky post
        #[arg(long)]
        bluesky: bool,
    },
    /// Show library statistics
    Report,
    /// Show or edit the reader profile
    Profile,
    /// Start the MCP server (stdio transport)
    Serve,
    /// Initialize a Git repository in the data directory
    Init {
        /// Remote repository URL
        #[arg(long)]
        remote: Option<String>,
    },
    /// Clone a library repository
    Clone {
        /// Repository URL or path to clone from
        url: String,
    },
}

pub use crate::util::slugify;
