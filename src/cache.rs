use anyhow::{Context, Result};
use rusqlite::{Connection, params};

use crate::store::Store;

pub struct Cache {
    conn: Connection,
}

impl Cache {
    /// Create a new in-memory cache backed by SQLite.
    pub fn new_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()
            .context("opening in-memory SQLite database")?;

        conn.execute_batch("
            CREATE TABLE IF NOT EXISTS books (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                author TEXT NOT NULL,
                category TEXT NOT NULL,
                genre TEXT,
                tags TEXT,
                pub_year INTEGER,
                pages INTEGER
            );

            CREATE TABLE IF NOT EXISTS connections (
                source_id TEXT NOT NULL,
                target_id TEXT NOT NULL,
                relationship TEXT NOT NULL,
                reason TEXT NOT NULL,
                PRIMARY KEY (source_id, target_id),
                FOREIGN KEY (source_id) REFERENCES books(id),
                FOREIGN KEY (target_id) REFERENCES books(id)
            );

            CREATE INDEX IF NOT EXISTS idx_books_category ON books(category);
        ").context("creating SQLite schema")?;

        Ok(Self { conn })
    }

    /// Clear all data and rebuild the cache from the YAML store.
    pub fn rebuild(&self, store: &Store) -> Result<()> {
        self.conn.execute_batch("DELETE FROM connections; DELETE FROM books;")
            .context("clearing SQLite tables")?;

        let books = store.load_all_books().context("loading books from store")?;

        for (id, book) in &books {
            let tags_json = serde_json::to_string(&book.tags)
                .context("serializing tags to JSON")?;
            self.conn.execute(
                "INSERT INTO books (id, title, author, category, genre, tags, pub_year, pages)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    id,
                    book.title,
                    book.author,
                    book.category,
                    book.genre,
                    tags_json,
                    book.pub_year,
                    book.pages,
                ],
            ).with_context(|| format!("inserting book {id}"))?;
        }

        for (id, book) in &books {
            for conn in &book.connections {
                let rel_str = serde_json::to_value(&conn.relationship)
                    .ok()
                    .and_then(|v| v.as_str().map(|s| s.to_string()))
                    .unwrap_or_default();
                self.conn.execute(
                    "INSERT OR IGNORE INTO connections (source_id, target_id, relationship, reason)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![id, conn.target, rel_str, conn.reason],
                ).with_context(|| format!("inserting connection {id} -> {}", conn.target))?;
            }
        }

        Ok(())
    }

    /// List books, optionally filtering by category and/or tag.
    /// Returns a list of (id, title, author) tuples.
    pub fn list_books(
        &self,
        category: Option<&str>,
        tag: Option<&str>,
    ) -> Result<Vec<(String, String, String)>> {
        let mut sql = "SELECT id, title, author FROM books WHERE 1=1".to_string();
        if category.is_some() {
            sql.push_str(" AND category = ?1");
        }
        if tag.is_some() {
            if category.is_some() {
                sql.push_str(" AND tags LIKE ?2");
            } else {
                sql.push_str(" AND tags LIKE ?1");
            }
        }
        sql.push_str(" ORDER BY title");

        let mut stmt = self.conn.prepare(&sql).context("preparing list_books query")?;

        let tag_pattern = tag.map(|t| format!("%\"{t}\"%"));

        let rows = match (category, tag_pattern.as_deref()) {
            (Some(cat), Some(tag_p)) => stmt.query_map(params![cat, tag_p], row_to_tuple)?,
            (Some(cat), None) => stmt.query_map(params![cat], row_to_tuple)?,
            (None, Some(tag_p)) => stmt.query_map(params![tag_p], row_to_tuple)?,
            (None, None) => stmt.query_map([], row_to_tuple)?,
        };

        rows.collect::<rusqlite::Result<Vec<_>>>()
            .context("reading list_books results")
    }

    /// LIKE search on title and author fields.
    /// Returns a list of (id, title, author) tuples.
    pub fn search(&self, query_str: &str) -> Result<Vec<(String, String, String)>> {
        let pattern = format!("%{query_str}%");
        let mut stmt = self.conn.prepare(
            "SELECT id, title, author FROM books
             WHERE title LIKE ?1 OR author LIKE ?1
             ORDER BY title",
        ).context("preparing search query")?;

        let rows = stmt.query_map(params![pattern], row_to_tuple)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .context("reading search results")
    }

    /// Get graph neighbors of a book (outgoing edges).
    /// Returns a list of (target_id, target_title, relationship) tuples.
    pub fn get_neighbors(&self, book_id: &str) -> Result<Vec<(String, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT c.target_id, b.title, c.relationship
             FROM connections c
             JOIN books b ON b.id = c.target_id
             WHERE c.source_id = ?1
             ORDER BY b.title",
        ).context("preparing get_neighbors query")?;

        let rows = stmt.query_map(params![book_id], row_to_tuple)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .context("reading get_neighbors results")
    }
}

fn row_to_tuple(row: &rusqlite::Row<'_>) -> rusqlite::Result<(String, String, String)> {
    Ok((
        row.get::<_, String>(0)?,
        row.get::<_, String>(1)?,
        row.get::<_, String>(2)?,
    ))
}
