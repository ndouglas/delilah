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
}

pub fn slugify(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<&str>>()
        .join("-")
}
