use std::sync::{Arc, Mutex};

use rmcp::{
    ErrorData, ServerHandler, ServiceExt,
    handler::server::router::tool::ToolRouter,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, Content, Implementation, ServerInfo},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::cache::Cache;
use crate::store::Store;

// ---------------------------------------------------------------------------
// Parameter structs
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct ListParams {
    /// Filter by category (optional)
    pub category: Option<String>,
    /// Filter by tag (optional)
    pub tag: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct ShowParams {
    /// Book ID (filename stem)
    pub id: String,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct SearchParams {
    /// Search query
    pub query: String,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GraphNeighborsParams {
    /// Book ID
    pub id: String,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct AddBookParams {
    /// Book title
    pub title: String,
    /// Author name(s)
    pub author: Option<String>,
    /// Category (e.g., system_design, game_design)
    pub category: Option<String>,
    /// Genre
    pub genre: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct UpdateEnrichmentParams {
    /// Book ID
    pub id: String,
    /// Summary of the book
    pub summary: Option<String>,
    /// Why you should read this book
    pub why_read: Option<String>,
    /// Expected value from reading
    pub expected_value: Option<String>,
    /// Difficulty level
    pub difficulty: Option<String>,
    /// Estimated hours to read
    pub estimated_hours: Option<u32>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct AddConnectionParams {
    /// Source book ID
    pub source: String,
    /// Target book ID
    pub target: String,
    /// Relationship type (leads_into, prerequisite, complements, alternative, deepens)
    pub relationship: String,
    /// Reason for the connection
    pub reason: String,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct AddNoteParams {
    /// Book ID
    pub id: String,
    /// Note text
    pub text: String,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct AddObservationParams {
    /// Observation text
    pub text: String,
}

// ---------------------------------------------------------------------------
// Server
// ---------------------------------------------------------------------------

/// Wraps `Cache` in a `Mutex` so `DelilahServer` can implement `Sync`
/// (rusqlite::Connection is not Sync).
struct SyncCache(Mutex<Cache>);

impl SyncCache {
    fn new(cache: Cache) -> Self {
        Self(Mutex::new(cache))
    }

    fn list_books(
        &self,
        category: Option<&str>,
        tag: Option<&str>,
    ) -> anyhow::Result<Vec<(String, String, String)>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).list_books(category, tag)
    }

    fn search(&self, query: &str) -> anyhow::Result<Vec<(String, String, String)>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).search(query)
    }

    fn get_neighbors(&self, book_id: &str) -> anyhow::Result<Vec<(String, String, String)>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).get_neighbors(book_id)
    }

    fn rebuild(&self, store: &Store) -> anyhow::Result<()> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).rebuild(store)
    }
}

#[derive(Clone)]
pub struct DelilahServer {
    store: Arc<Store>,
    cache: Arc<SyncCache>,
    tool_router: ToolRouter<Self>,
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for DelilahServer {
    fn get_info(&self) -> ServerInfo {
        let mut info = ServerInfo::default();
        info.server_info = Implementation::new("delilah", env!("CARGO_PKG_VERSION"));
        info
    }
}

#[tool_router(router = tool_router)]
impl DelilahServer {
    pub fn new(store: Arc<Store>, cache: Cache) -> Self {
        Self {
            store,
            cache: Arc::new(SyncCache::new(cache)),
            tool_router: Self::tool_router(),
        }
    }

    /// Start the MCP server over stdio transport.
    pub async fn start(self) -> anyhow::Result<()> {
        let service = self.serve(rmcp::transport::io::stdio()).await?;
        service.waiting().await?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Read tools
    // -----------------------------------------------------------------------

    #[tool(description = "List books in the library, optionally filtered by category or tag")]
    async fn delilah_list(
        &self,
        Parameters(params): Parameters<ListParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let results = self
            .cache
            .list_books(params.category.as_deref(), params.tag.as_deref())
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        if results.is_empty() {
            return Ok(CallToolResult::success(vec![Content::text("No books found.")]));
        }

        let lines: Vec<String> = results
            .iter()
            .map(|(id, title, author)| format!("{:<30} {:<30} {}", id, title, author))
            .collect();
        Ok(CallToolResult::success(vec![Content::text(lines.join("\n"))]))
    }

    #[tool(description = "Show full details for a specific book by ID")]
    async fn delilah_show(
        &self,
        Parameters(params): Parameters<ShowParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let book = self
            .store
            .load_book(&params.id)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        let yaml = serde_yaml::to_string(&book)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(yaml)]))
    }

    #[tool(description = "Search books by title or author")]
    async fn delilah_search(
        &self,
        Parameters(params): Parameters<SearchParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let results = self
            .cache
            .search(&params.query)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        if results.is_empty() {
            return Ok(CallToolResult::success(vec![Content::text(format!(
                "No books matching '{}'",
                params.query
            ))]));
        }

        let lines: Vec<String> = results
            .iter()
            .map(|(id, title, author)| format!("{:<30} {:<30} {}", id, title, author))
            .collect();
        Ok(CallToolResult::success(vec![Content::text(lines.join("\n"))]))
    }

    #[tool(description = "Get graph neighbors (connections) of a book")]
    async fn delilah_graph_neighbors(
        &self,
        Parameters(params): Parameters<GraphNeighborsParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let neighbors = self
            .cache
            .get_neighbors(&params.id)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        if neighbors.is_empty() {
            return Ok(CallToolResult::success(vec![Content::text(format!(
                "No connections found for '{}'",
                params.id
            ))]));
        }

        let lines: Vec<String> = neighbors
            .iter()
            .map(|(target_id, title, rel)| format!("→ {} ({}) — {}", target_id, rel, title))
            .collect();
        Ok(CallToolResult::success(vec![Content::text(lines.join("\n"))]))
    }

    #[tool(description = "Return the reader profile as YAML")]
    async fn delilah_profile(&self) -> Result<CallToolResult, ErrorData> {
        let profile = self
            .store
            .load_profile()
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        let yaml = serde_yaml::to_string(&profile)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(yaml)]))
    }

    #[tool(description = "Return library statistics: book count, categories, enriched count")]
    async fn delilah_report(&self) -> Result<CallToolResult, ErrorData> {
        let books = self
            .store
            .load_all_books()
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        let total = books.len();
        let enriched = books.iter().filter(|(_, b)| b.enrichment.is_some()).count();

        let mut categories: std::collections::HashMap<&str, usize> =
            std::collections::HashMap::new();
        for (_, book) in &books {
            *categories.entry(book.category.as_str()).or_insert(0) += 1;
        }

        let mut cat_lines: Vec<String> = categories
            .iter()
            .map(|(cat, count)| format!("  {}: {}", cat, count))
            .collect();
        cat_lines.sort();

        let report = format!(
            "Total books: {}\nEnriched:    {}\nCategories:\n{}",
            total,
            enriched,
            cat_lines.join("\n")
        );

        Ok(CallToolResult::success(vec![Content::text(report)]))
    }

    // -----------------------------------------------------------------------
    // Write tools
    // -----------------------------------------------------------------------

    #[tool(description = "Add a new book to the library")]
    async fn delilah_add(
        &self,
        Parameters(params): Parameters<AddBookParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let id = crate::util::slugify(&params.title);
        let book = crate::model::book::Book {
            title: params.title,
            author: params.author.unwrap_or_else(|| "Unknown".to_string()),
            isbn: None,
            pages: None,
            pub_year: None,
            genre: params.genre,
            tags: vec![],
            enrichment: None,
            connections: vec![],
            notes: vec![],
            added: chrono::Local::now().date_naive(),
            category: params.category.unwrap_or_else(|| "uncategorized".to_string()),
        };

        self.store
            .save_book(&id, &book)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        self.cache
            .rebuild(&self.store)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(format!(
            "Added: {}",
            id
        ))]))
    }

    #[tool(description = "Update enrichment fields on a book")]
    async fn delilah_update_enrichment(
        &self,
        Parameters(params): Parameters<UpdateEnrichmentParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let mut book = self
            .store
            .load_book(&params.id)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        let mut enrichment = book
            .enrichment
            .unwrap_or(crate::model::book::Enrichment {
                summary: None,
                why_read: None,
                expected_value: None,
                difficulty: None,
                estimated_hours: None,
            });

        if params.summary.is_some() {
            enrichment.summary = params.summary;
        }
        if params.why_read.is_some() {
            enrichment.why_read = params.why_read;
        }
        if params.expected_value.is_some() {
            enrichment.expected_value = params.expected_value;
        }
        if params.difficulty.is_some() {
            enrichment.difficulty = params.difficulty;
        }
        if params.estimated_hours.is_some() {
            enrichment.estimated_hours = params.estimated_hours;
        }

        book.enrichment = Some(enrichment);

        self.store
            .save_book(&params.id, &book)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(format!(
            "Enrichment updated for: {}",
            params.id
        ))]))
    }

    #[tool(description = "Add a graph connection between two books")]
    async fn delilah_add_connection(
        &self,
        Parameters(params): Parameters<AddConnectionParams>,
    ) -> Result<CallToolResult, ErrorData> {
        // Validate target exists
        self.store
            .load_book(&params.target)
            .map_err(|e| ErrorData::internal_error(format!("Target book not found: {}", e), None))?;

        let rel: crate::model::book::RelationshipType =
            serde_yaml::from_str(&format!("\"{}\"", params.relationship)).map_err(|_| {
                ErrorData::internal_error(
                    format!(
                        "Invalid relationship type '{}'. Must be one of: leads_into, prerequisite, complements, alternative, deepens",
                        params.relationship
                    ),
                    None,
                )
            })?;

        let mut book = self
            .store
            .load_book(&params.source)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        book.connections.push(crate::model::book::Connection {
            target: params.target.clone(),
            relationship: rel,
            reason: params.reason,
        });

        self.store
            .save_book(&params.source, &book)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        self.cache
            .rebuild(&self.store)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(format!(
            "Connected {} → {}",
            params.source, params.target
        ))]))
    }

    #[tool(description = "Add a note to a book")]
    async fn delilah_add_note(
        &self,
        Parameters(params): Parameters<AddNoteParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let mut book = self
            .store
            .load_book(&params.id)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        book.notes.push(crate::model::book::Note {
            text: params.text,
            date: chrono::Local::now().date_naive(),
        });

        self.store
            .save_book(&params.id, &book)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(format!(
            "Note added to {}",
            params.id
        ))]))
    }

    #[tool(description = "Add an observation to the reader profile")]
    async fn delilah_add_observation(
        &self,
        Parameters(params): Parameters<AddObservationParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let mut profile = self
            .store
            .load_profile()
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        profile.observations.push(params.text);

        self.store
            .save_profile(&profile)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(
            "Observation added to profile",
        )]))
    }

    #[tool(description = "Rebuild the SQLite cache from YAML files")]
    async fn delilah_rebuild(&self) -> Result<CallToolResult, ErrorData> {
        self.cache
            .rebuild(&self.store)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        let count = self
            .store
            .list_book_ids()
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?
            .len();

        Ok(CallToolResult::success(vec![Content::text(format!(
            "Cache rebuilt with {} books",
            count
        ))]))
    }
}
