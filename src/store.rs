use crate::git::GitRepo;
use crate::model::book::Book;
use crate::model::profile::Profile;
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct Store {
    data_dir: PathBuf,
    git: Mutex<Option<GitRepo>>,
}

impl Store {
    pub fn new(data_dir: PathBuf) -> Self {
        let git = GitRepo::open(&data_dir);
        Self { data_dir, git: Mutex::new(git) }
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    fn books_dir(&self) -> PathBuf {
        self.data_dir.join("books")
    }

    fn book_path(&self, id: &str) -> PathBuf {
        self.books_dir().join(format!("{id}.yaml"))
    }

    fn profile_path(&self) -> PathBuf {
        self.data_dir.join("profile.yaml")
    }

    pub fn save_book(&self, id: &str, book: &Book) -> Result<()> {
        let dir = self.books_dir();
        fs::create_dir_all(&dir).context("creating books directory")?;
        let yaml = serde_yaml::to_string(book).context("serializing book")?;
        fs::write(self.book_path(id), yaml).context("writing book file")?;
        if let Some(git) = self.git.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            let rel_path = format!("books/{id}.yaml");
            git.stage_and_commit(&[&rel_path], &format!("Update {id}"))?;
        }
        Ok(())
    }

    pub fn load_book(&self, id: &str) -> Result<Book> {
        let path = self.book_path(id);
        let contents = fs::read_to_string(&path)
            .with_context(|| format!("reading book file: {}", path.display()))?;
        let book: Book = serde_yaml::from_str(&contents)
            .with_context(|| format!("parsing book file: {}", path.display()))?;
        Ok(book)
    }

    pub fn list_book_ids(&self) -> Result<Vec<String>> {
        let dir = self.books_dir();
        if !dir.exists() {
            return Ok(vec![]);
        }
        let mut ids = Vec::new();
        for entry in fs::read_dir(&dir).context("reading books directory")? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("yaml") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    ids.push(stem.to_string());
                }
            }
        }
        Ok(ids)
    }

    pub fn load_all_books(&self) -> Result<Vec<(String, Book)>> {
        let ids = self.list_book_ids()?;
        let mut books = Vec::new();
        for id in ids {
            let book = self.load_book(&id)?;
            books.push((id, book));
        }
        Ok(books)
    }

    pub fn delete_book(&self, id: &str) -> Result<()> {
        let path = self.book_path(id);
        fs::remove_file(&path)
            .with_context(|| format!("deleting book file: {}", path.display()))?;
        if let Some(git) = self.git.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            let rel_path = format!("books/{id}.yaml");
            git.stage_deletion_and_commit(&[&rel_path], &format!("Delete {id}"))?;
        }
        Ok(())
    }

    pub fn save_profile(&self, profile: &Profile) -> Result<()> {
        fs::create_dir_all(&self.data_dir).context("creating data directory")?;
        let yaml = serde_yaml::to_string(profile).context("serializing profile")?;
        fs::write(self.profile_path(), yaml).context("writing profile file")?;
        if let Some(git) = self.git.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            git.stage_and_commit(&["profile.yaml"], "Update profile")?;
        }
        Ok(())
    }

    pub fn load_profile(&self) -> Result<Profile> {
        let path = self.profile_path();
        let contents = fs::read_to_string(&path)
            .with_context(|| format!("reading profile: {}", path.display()))?;
        let profile: Profile = serde_yaml::from_str(&contents)
            .with_context(|| format!("parsing profile: {}", path.display()))?;
        Ok(profile)
    }
}
