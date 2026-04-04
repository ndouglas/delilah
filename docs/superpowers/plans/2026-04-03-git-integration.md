# Git Integration Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add automatic Git-backed version control and sync to Delilah's YAML data directory, with `init` and `clone` setup commands and a config file for persisting the data directory path.

**Architecture:** A new `GitRepo` struct (`src/git.rs`) wraps `git2::Repository` for local operations and shells out to the `git` CLI for network operations (push/pull). `Store` gains an `Option<GitRepo>` that activates when the data directory has a `.git`. A new `Config` struct (`src/config.rs`) handles loading/saving `~/.config/delilah/config.yaml`. Two new CLI commands (`init`, `clone`) handle setup.

**Tech Stack:** `git2` (bundled) for local Git ops, `std::process::Command` for push/pull, `serde_yaml` for config file.

**Spec:** `docs/superpowers/specs/2026-04-03-git-integration-design.md`

---

## File Structure

| Action | File | Responsibility |
|--------|------|----------------|
| Create | `src/config.rs` | Load/save config, resolve data directory |
| Create | `src/git.rs` | Git operations (local via git2, network via CLI) |
| Modify | `src/lib.rs` | Add `pub mod config; pub mod git;` |
| Modify | `src/store.rs` | Add `Option<GitRepo>`, wrap mutations with sync |
| Modify | `src/cli.rs` | Add `Init` and `Clone` command variants |
| Modify | `src/main.rs` | Wire config resolution, init/clone commands |
| Modify | `Cargo.toml` | Add `git2` dependency |
| Create | `tests/config_test.rs` | Config loading/saving/resolution tests |
| Create | `tests/git_test.rs` | GitRepo unit tests |
| Create | `tests/store_git_test.rs` | Store + Git integration tests |
| Create | `tests/cli_init_clone_test.rs` | CLI init/clone command tests |

---

### Task 1: Add `git2` dependency

**Files:**
- Modify: `Cargo.toml`

- [ ] **Step 1: Add git2 to Cargo.toml**

Add to `[dependencies]`:

```toml
git2 = { version = "0.20", features = ["bundled"] }
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo check`
Expected: compiles successfully (git2 bundled builds libgit2 from source, may take a minute on first build)

- [ ] **Step 3: Commit**

```bash
git add Cargo.toml Cargo.lock
git commit -m "Add git2 dependency for Git integration"
```

---

### Task 2: Config module

**Files:**
- Create: `src/config.rs`
- Modify: `src/lib.rs`
- Create: `tests/config_test.rs`

- [ ] **Step 1: Write the failing test for config loading**

Create `tests/config_test.rs`:

```rust
use tempfile::TempDir;
use std::fs;

#[test]
fn test_load_config_from_file() {
    let dir = TempDir::new().unwrap();
    let config_path = dir.path().join("config.yaml");
    fs::write(&config_path, "data_dir: /tmp/my-library\n").unwrap();

    let config = delilah::config::Config::load_from(Some(&config_path)).unwrap();
    assert_eq!(config.data_dir, Some(std::path::PathBuf::from("/tmp/my-library")));
}

#[test]
fn test_load_config_missing_file_returns_defaults() {
    let dir = TempDir::new().unwrap();
    let config_path = dir.path().join("nonexistent.yaml");

    let config = delilah::config::Config::load_from(Some(&config_path)).unwrap();
    assert_eq!(config.data_dir, None);
}

#[test]
fn test_save_config() {
    let dir = TempDir::new().unwrap();
    let config_path = dir.path().join("config.yaml");

    let config = delilah::config::Config {
        data_dir: Some(std::path::PathBuf::from("/tmp/my-library")),
        git: delilah::config::GitConfig::default(),
    };
    config.save_to(&config_path).unwrap();

    let loaded = delilah::config::Config::load_from(Some(&config_path)).unwrap();
    assert_eq!(loaded.data_dir, config.data_dir);
}

#[test]
fn test_git_config_default_timeout() {
    let config = delilah::config::Config::default();
    assert_eq!(config.git.sync_timeout_secs, 300);
}

#[test]
fn test_resolve_data_dir_flag_wins() {
    let flag = Some(std::path::PathBuf::from("/flag/path"));
    let config = delilah::config::Config {
        data_dir: Some(std::path::PathBuf::from("/config/path")),
        git: delilah::config::GitConfig::default(),
    };

    let resolved = delilah::config::resolve_data_dir(flag.as_deref(), &config);
    assert_eq!(resolved, std::path::PathBuf::from("/flag/path"));
}

#[test]
fn test_resolve_data_dir_falls_back_to_config() {
    let config = delilah::config::Config {
        data_dir: Some(std::path::PathBuf::from("/config/path")),
        git: delilah::config::GitConfig::default(),
    };

    let resolved = delilah::config::resolve_data_dir(None, &config);
    assert_eq!(resolved, std::path::PathBuf::from("/config/path"));
}
```

- [ ] **Step 2: Add module declaration**

Add to `src/lib.rs`:

```rust
pub mod config;
```

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test --test config_test`
Expected: FAIL — `src/config.rs` does not exist

- [ ] **Step 4: Implement the config module**

Create `src/config.rs`:

```rust
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Config {
    pub data_dir: Option<PathBuf>,
    #[serde(default)]
    pub git: GitConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GitConfig {
    #[serde(default = "default_sync_timeout")]
    pub sync_timeout_secs: u64,
}

impl Default for GitConfig {
    fn default() -> Self {
        Self {
            sync_timeout_secs: default_sync_timeout(),
        }
    }
}

fn default_sync_timeout() -> u64 {
    300
}

impl Config {
    /// Load config from a specific path. Returns defaults if the file does not exist.
    pub fn load_from(path: Option<&Path>) -> Result<Self> {
        let Some(path) = path else {
            return Ok(Self::default());
        };
        if !path.exists() {
            return Ok(Self::default());
        }
        let contents = std::fs::read_to_string(path)
            .with_context(|| format!("reading config: {}", path.display()))?;
        let config: Config = serde_yaml::from_str(&contents)
            .with_context(|| format!("parsing config: {}", path.display()))?;
        Ok(config)
    }

    /// Load config from the default location (~/.config/delilah/config.yaml).
    pub fn load_default() -> Result<Self> {
        let path = default_config_path();
        Self::load_from(path.as_deref())
    }

    /// Save config to the given path, creating parent directories if needed.
    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating config directory: {}", parent.display()))?;
        }
        let yaml = serde_yaml::to_string(self).context("serializing config")?;
        std::fs::write(path, yaml)
            .with_context(|| format!("writing config: {}", path.display()))?;
        Ok(())
    }
}

/// Returns ~/.config/delilah/config.yaml if the home directory can be determined.
pub fn default_config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("delilah").join("config.yaml"))
}

/// Resolve the data directory from flag > config > OS default.
pub fn resolve_data_dir(flag: Option<&Path>, config: &Config) -> PathBuf {
    if let Some(flag_path) = flag {
        return flag_path.to_path_buf();
    }
    if let Some(config_path) = &config.data_dir {
        return config_path.clone();
    }
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("delilah")
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test --test config_test`
Expected: all 6 tests PASS

- [ ] **Step 6: Commit**

```bash
git add src/config.rs src/lib.rs tests/config_test.rs
git commit -m "Add config module for persistent data_dir and Git settings"
```

---

### Task 3: Git module — local operations

**Files:**
- Create: `src/git.rs`
- Modify: `src/lib.rs`
- Create: `tests/git_test.rs`

- [ ] **Step 1: Write failing tests for local Git operations**

Create `tests/git_test.rs`:

```rust
use tempfile::TempDir;
use std::fs;

#[test]
fn test_init_creates_git_repo() {
    let dir = TempDir::new().unwrap();
    let repo = delilah::git::GitRepo::init(dir.path(), None).unwrap();
    assert!(dir.path().join(".git").exists());
    assert!(!repo.has_remote());
}

#[test]
fn test_init_with_remote() {
    let dir = TempDir::new().unwrap();
    let repo = delilah::git::GitRepo::init(dir.path(), Some("https://example.com/repo.git")).unwrap();
    assert!(repo.has_remote());
}

#[test]
fn test_open_existing_repo() {
    let dir = TempDir::new().unwrap();
    delilah::git::GitRepo::init(dir.path(), None).unwrap();

    let repo = delilah::git::GitRepo::open(dir.path()).unwrap();
    assert!(!repo.has_remote());
}

#[test]
fn test_open_non_repo_returns_none() {
    let dir = TempDir::new().unwrap();
    let result = delilah::git::GitRepo::open(dir.path());
    assert!(result.is_none());
}

#[test]
fn test_stage_and_commit() {
    let dir = TempDir::new().unwrap();
    let repo = delilah::git::GitRepo::init(dir.path(), None).unwrap();

    // Create a file
    let books_dir = dir.path().join("books");
    fs::create_dir_all(&books_dir).unwrap();
    fs::write(books_dir.join("test-book.yaml"), "title: Test\n").unwrap();

    repo.stage_and_commit(&["books/test-book.yaml"], "Add test book").unwrap();

    // Verify commit exists by checking HEAD is valid
    assert!(!repo.is_dirty().unwrap());
}

#[test]
fn test_stage_and_commit_multiple_files() {
    let dir = TempDir::new().unwrap();
    let repo = delilah::git::GitRepo::init(dir.path(), None).unwrap();

    let books_dir = dir.path().join("books");
    fs::create_dir_all(&books_dir).unwrap();
    fs::write(books_dir.join("book-a.yaml"), "title: A\n").unwrap();
    fs::write(books_dir.join("book-b.yaml"), "title: B\n").unwrap();

    repo.stage_and_commit(&["books/book-a.yaml", "books/book-b.yaml"], "Add two books").unwrap();
    assert!(!repo.is_dirty().unwrap());
}

#[test]
fn test_is_dirty_detects_untracked_files() {
    let dir = TempDir::new().unwrap();
    let repo = delilah::git::GitRepo::init(dir.path(), None).unwrap();

    // Need an initial commit for is_dirty to work
    fs::write(dir.path().join("init.txt"), "init\n").unwrap();
    repo.stage_and_commit(&["init.txt"], "Initial commit").unwrap();

    // Create untracked file
    fs::write(dir.path().join("new.txt"), "new\n").unwrap();
    assert!(repo.is_dirty().unwrap());
}

#[test]
fn test_clone_repo() {
    // Set up a bare repo to clone from
    let bare_dir = TempDir::new().unwrap();
    let bare_repo = git2::Repository::init_bare(bare_dir.path()).unwrap();

    // Add a commit to the bare repo so it has a HEAD
    {
        let sig = bare_repo.signature().unwrap_or_else(|_|
            git2::Signature::now("Test", "test@test.com").unwrap()
        );
        let tree_id = bare_repo.treebuilder(None).unwrap().write().unwrap();
        let tree = bare_repo.find_tree(tree_id).unwrap();
        bare_repo.commit(Some("refs/heads/main"), &sig, &sig, "Initial", &tree, &[]).unwrap();
        bare_repo.set_head("refs/heads/main").unwrap();
    }

    let clone_dir = TempDir::new().unwrap();
    let repo = delilah::git::GitRepo::clone(
        bare_dir.path().to_str().unwrap(),
        clone_dir.path(),
    ).unwrap();

    assert!(clone_dir.path().join(".git").exists());
    assert!(repo.has_remote());
}
```

- [ ] **Step 2: Add module declaration**

Add to `src/lib.rs`:

```rust
pub mod git;
```

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test --test git_test`
Expected: FAIL — `src/git.rs` does not exist

- [ ] **Step 4: Implement the git module (local operations)**

Create `src/git.rs`:

```rust
use anyhow::{Context, Result};
use std::path::Path;

pub struct GitRepo {
    repo: git2::Repository,
}

impl GitRepo {
    /// Initialize a new Git repository. Optionally add a remote named "origin".
    pub fn init(path: &Path, remote_url: Option<&str>) -> Result<Self> {
        let repo = git2::Repository::init(path)
            .with_context(|| format!("initializing git repo at {}", path.display()))?;

        if let Some(url) = remote_url {
            repo.remote("origin", url)
                .with_context(|| format!("adding remote: {url}"))?;
        }

        Ok(Self { repo })
    }

    /// Open an existing Git repository. Returns None if the directory is not a repo.
    pub fn open(path: &Path) -> Option<Self> {
        git2::Repository::open(path).ok().map(|repo| Self { repo })
    }

    /// Clone a repository from a URL into the given path.
    pub fn clone(url: &str, into: &Path) -> Result<Self> {
        let repo = git2::build::RepoBuilder::new()
            .clone(url, into)
            .with_context(|| format!("cloning {url} into {}", into.display()))?;
        Ok(Self { repo })
    }

    /// Check if a remote named "origin" is configured.
    pub fn has_remote(&self) -> bool {
        self.repo.find_remote("origin").is_ok()
    }

    /// Check if the working directory has uncommitted or untracked changes.
    pub fn is_dirty(&self) -> Result<bool> {
        let mut opts = git2::StatusOptions::new();
        opts.include_untracked(true);
        let statuses = self.repo.statuses(Some(&mut opts))
            .context("checking repo status")?;
        Ok(!statuses.is_empty())
    }

    /// Stage the given paths (relative to repo root) and create a commit.
    pub fn stage_and_commit(&self, paths: &[&str], message: &str) -> Result<()> {
        let mut index = self.repo.index().context("opening index")?;
        for path in paths {
            index.add_path(Path::new(path))
                .with_context(|| format!("staging {path}"))?;
        }
        index.write().context("writing index")?;

        let tree_oid = index.write_tree().context("writing tree")?;
        let tree = self.repo.find_tree(tree_oid).context("finding tree")?;

        let sig = self.repo.signature().or_else(|_|
            git2::Signature::now("Delilah", "delilah@localhost")
        ).context("creating signature")?;

        let parent = self.repo.head().ok().and_then(|h| h.peel_to_commit().ok());
        let parents: Vec<&git2::Commit> = parent.iter().collect();

        self.repo
            .commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
            .context("creating commit")?;

        Ok(())
    }

    /// Pull from remote using the git CLI. Uses --strategy-option theirs for LWW.
    pub fn pull(&self) -> Result<()> {
        let workdir = self.repo.workdir()
            .context("repo has no working directory")?;

        let output = std::process::Command::new("git")
            .args(["pull", "--strategy-option", "theirs"])
            .current_dir(workdir)
            .output()
            .context("running git pull")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("git pull failed: {stderr}");
        }
        Ok(())
    }

    /// Push to remote using the git CLI.
    pub fn push(&self) -> Result<()> {
        let workdir = self.repo.workdir()
            .context("repo has no working directory")?;

        let output = std::process::Command::new("git")
            .args(["push"])
            .current_dir(workdir)
            .output()
            .context("running git push")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("git push failed: {stderr}");
        }
        Ok(())
    }
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test --test git_test`
Expected: all 8 tests PASS

- [ ] **Step 6: Run all existing tests to verify no regressions**

Run: `cargo test`
Expected: all tests PASS

- [ ] **Step 7: Commit**

```bash
git add src/git.rs src/lib.rs tests/git_test.rs
git commit -m "Add git module with local operations via git2 and network via CLI"
```

---

### Task 4: Store + Git integration

**Files:**
- Modify: `src/store.rs`
- Create: `tests/store_git_test.rs`

- [ ] **Step 1: Write failing tests for Store with Git**

Create `tests/store_git_test.rs`:

```rust
use delilah::model::book::Book;
use delilah::store::Store;
use chrono::NaiveDate;
use tempfile::TempDir;

fn make_test_book(title: &str, category: &str) -> Book {
    Book {
        title: title.to_string(),
        author: "Test Author".to_string(),
        isbn: None,
        pages: None,
        pub_year: None,
        genre: None,
        tags: vec![],
        enrichment: None,
        connections: vec![],
        notes: vec![],
        added: NaiveDate::from_ymd_opt(2026, 4, 2).unwrap(),
        category: category.to_string(),
    }
}

#[test]
fn test_save_book_creates_commit_in_git_repo() {
    let dir = TempDir::new().unwrap();
    delilah::git::GitRepo::init(dir.path(), None).unwrap();

    let store = Store::new(dir.path().to_path_buf());
    store.save_book("test-book", &make_test_book("Test Book", "testing")).unwrap();

    // Verify a commit was created
    let repo = git2::Repository::open(dir.path()).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    assert!(head.message().unwrap().contains("test-book"));
}

#[test]
fn test_delete_book_creates_commit_in_git_repo() {
    let dir = TempDir::new().unwrap();
    delilah::git::GitRepo::init(dir.path(), None).unwrap();

    let store = Store::new(dir.path().to_path_buf());
    store.save_book("doomed", &make_test_book("Doomed", "cat")).unwrap();
    store.delete_book("doomed").unwrap();

    let repo = git2::Repository::open(dir.path()).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    assert!(head.message().unwrap().contains("doomed"));
}

#[test]
fn test_save_profile_creates_commit_in_git_repo() {
    let dir = TempDir::new().unwrap();
    delilah::git::GitRepo::init(dir.path(), None).unwrap();

    let store = Store::new(dir.path().to_path_buf());
    let profile = delilah::model::profile::Profile {
        name: "Nathan".to_string(),
        background: "Engineer".to_string(),
        goals: vec![],
        reading_style: None,
        observations: vec![],
    };
    store.save_profile(&profile).unwrap();

    let repo = git2::Repository::open(dir.path()).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    assert!(head.message().unwrap().contains("profile"));
}

#[test]
fn test_store_works_without_git_repo() {
    let dir = TempDir::new().unwrap();
    // No git init — should work exactly as before
    let store = Store::new(dir.path().to_path_buf());
    store.save_book("test-book", &make_test_book("Test Book", "testing")).unwrap();

    let loaded = store.load_book("test-book").unwrap();
    assert_eq!(loaded.title, "Test Book");
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --test store_git_test`
Expected: FAIL — `save_book` doesn't create Git commits yet

- [ ] **Step 3: Modify Store to integrate Git**

Modify `src/store.rs`. The `Store::new` constructor should detect `.git` and open the repo. Each mutation method should stage + commit after writing. The sync timeout and network operations (pull/push) will be added in a later task to keep this change focused.

Replace the full contents of `src/store.rs`:

```rust
use crate::git::GitRepo;
use crate::model::book::Book;
use crate::model::profile::Profile;
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Store {
    data_dir: PathBuf,
    git: Option<GitRepo>,
}

impl Store {
    pub fn new(data_dir: PathBuf) -> Self {
        let git = GitRepo::open(&data_dir);
        Self { data_dir, git }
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

        if let Some(git) = &self.git {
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

        if let Some(git) = &self.git {
            // Stage the deletion and commit
            let rel_path = format!("books/{id}.yaml");
            git.stage_deletion_and_commit(&[&rel_path], &format!("Delete {id}"))?;
        }
        Ok(())
    }

    pub fn save_profile(&self, profile: &Profile) -> Result<()> {
        fs::create_dir_all(&self.data_dir).context("creating data directory")?;
        let yaml = serde_yaml::to_string(profile).context("serializing profile")?;
        fs::write(self.profile_path(), yaml).context("writing profile file")?;

        if let Some(git) = &self.git {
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
```

- [ ] **Step 4: Add `stage_deletion_and_commit` to GitRepo**

Add to `src/git.rs`:

```rust
    /// Stage file deletions (by removing from index) and commit.
    pub fn stage_deletion_and_commit(&self, paths: &[&str], message: &str) -> Result<()> {
        let mut index = self.repo.index().context("opening index")?;
        for path in paths {
            index.remove_path(Path::new(path))
                .with_context(|| format!("staging deletion of {path}"))?;
        }
        index.write().context("writing index")?;

        let tree_oid = index.write_tree().context("writing tree")?;
        let tree = self.repo.find_tree(tree_oid).context("finding tree")?;

        let sig = self.repo.signature().or_else(|_|
            git2::Signature::now("Delilah", "delilah@localhost")
        ).context("creating signature")?;

        let parent = self.repo.head().ok().and_then(|h| h.peel_to_commit().ok());
        let parents: Vec<&git2::Commit> = parent.iter().collect();

        self.repo
            .commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
            .context("creating commit")?;

        Ok(())
    }
```

- [ ] **Step 5: Run the new tests**

Run: `cargo test --test store_git_test`
Expected: all 4 tests PASS

- [ ] **Step 6: Run all existing tests to verify no regressions**

Run: `cargo test`
Expected: all tests PASS. Existing store tests still pass because they don't init a git repo, so `git` is `None`.

- [ ] **Step 7: Commit**

```bash
git add src/store.rs src/git.rs tests/store_git_test.rs
git commit -m "Integrate Git auto-commit into Store mutations"
```

---

### Task 5: Network sync with timeout

**Files:**
- Modify: `src/store.rs`
- Modify: `src/git.rs`
- Modify: `tests/store_git_test.rs`

- [ ] **Step 1: Write failing test for sync behavior**

Add to `tests/store_git_test.rs`:

```rust
#[test]
fn test_save_book_pushes_to_remote() {
    // Set up bare remote
    let bare_dir = TempDir::new().unwrap();
    git2::Repository::init_bare(bare_dir.path()).unwrap();

    // Set up local repo with remote
    let local_dir = TempDir::new().unwrap();
    let git_repo = delilah::git::GitRepo::init(
        local_dir.path(),
        Some(bare_dir.path().to_str().unwrap()),
    ).unwrap();

    // Need an initial commit + push to set up tracking
    std::fs::write(local_dir.path().join(".gitkeep"), "").unwrap();
    git_repo.stage_and_commit(&[".gitkeep"], "Initial commit").unwrap();
    git_repo.push().unwrap();

    // Now use Store with sync_timeout_secs = 0 (always sync)
    let store = Store::new_with_sync_timeout(local_dir.path().to_path_buf(), 0);
    store.save_book("test-book", &make_test_book("Test Book", "testing")).unwrap();

    // Clone elsewhere and verify the book arrived
    let verify_dir = TempDir::new().unwrap();
    delilah::git::GitRepo::clone(
        bare_dir.path().to_str().unwrap(),
        verify_dir.path(),
    ).unwrap();
    let verify_store = Store::new(verify_dir.path().to_path_buf());
    let book = verify_store.load_book("test-book").unwrap();
    assert_eq!(book.title, "Test Book");
}
```

- [ ] **Step 2: Run to verify it fails**

Run: `cargo test --test store_git_test test_save_book_pushes_to_remote`
Expected: FAIL — `new_with_sync_timeout` doesn't exist

- [ ] **Step 3: Add sync timeout to Store**

Add `last_sync` tracking and `sync_timeout_secs` to `Store`. Modify `src/store.rs`:

Add these fields and methods to the `Store` struct:

```rust
use std::time::Instant;
use std::cell::Cell;

pub struct Store {
    data_dir: PathBuf,
    git: Option<GitRepo>,
    sync_timeout_secs: u64,
    last_sync: Cell<Option<Instant>>,
}
```

Update constructors:

```rust
    pub fn new(data_dir: PathBuf) -> Self {
        let git = GitRepo::open(&data_dir);
        Self {
            data_dir,
            git,
            sync_timeout_secs: 300,
            last_sync: Cell::new(None),
        }
    }

    pub fn new_with_sync_timeout(data_dir: PathBuf, sync_timeout_secs: u64) -> Self {
        let git = GitRepo::open(&data_dir);
        Self {
            data_dir,
            git,
            sync_timeout_secs,
            last_sync: Cell::new(None),
        }
    }
```

Add a private sync helper:

```rust
    /// Pull from remote if enough time has elapsed since last sync.
    /// Push after a successful commit. Warnings are printed to stderr
    /// but do not prevent the local operation from succeeding.
    fn maybe_pull(&self) {
        let Some(git) = &self.git else { return };
        if !git.has_remote() { return };

        let should_pull = match self.last_sync.get() {
            None => true,
            Some(last) => last.elapsed().as_secs() >= self.sync_timeout_secs,
        };

        if should_pull {
            if let Err(e) = git.pull() {
                eprintln!("Warning: git pull failed: {e}");
            }
            self.last_sync.set(Some(Instant::now()));
        }
    }

    fn maybe_push(&self) {
        let Some(git) = &self.git else { return };
        if !git.has_remote() { return };

        if let Err(e) = git.push() {
            eprintln!("Warning: git push failed: {e}");
        }
    }
```

Update `save_book` to use the sync helpers:

```rust
    pub fn save_book(&self, id: &str, book: &Book) -> Result<()> {
        self.maybe_pull();

        let dir = self.books_dir();
        fs::create_dir_all(&dir).context("creating books directory")?;
        let yaml = serde_yaml::to_string(book).context("serializing book")?;
        fs::write(self.book_path(id), yaml).context("writing book file")?;

        if let Some(git) = &self.git {
            let rel_path = format!("books/{id}.yaml");
            git.stage_and_commit(&[&rel_path], &format!("Update {id}"))?;
            self.maybe_push();
        }
        Ok(())
    }
```

Apply the same `maybe_pull()` / `maybe_push()` pattern to `delete_book` and `save_profile`.

- [ ] **Step 4: Fix git push to handle initial push (set upstream)**

Modify the `push` method in `src/git.rs` to handle repos that don't yet have an upstream tracking branch:

```rust
    /// Push to remote using the git CLI.
    pub fn push(&self) -> Result<()> {
        let workdir = self.repo.workdir()
            .context("repo has no working directory")?;

        // Try normal push first
        let output = std::process::Command::new("git")
            .args(["push"])
            .current_dir(workdir)
            .output()
            .context("running git push")?;

        if output.status.success() {
            return Ok(());
        }

        // If that fails, try setting upstream
        let output = std::process::Command::new("git")
            .args(["push", "--set-upstream", "origin", "HEAD"])
            .current_dir(workdir)
            .output()
            .context("running git push --set-upstream")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("git push failed: {stderr}");
        }
        Ok(())
    }
```

- [ ] **Step 5: Run the new test**

Run: `cargo test --test store_git_test test_save_book_pushes_to_remote`
Expected: PASS

- [ ] **Step 6: Run all tests**

Run: `cargo test`
Expected: all tests PASS

- [ ] **Step 7: Commit**

```bash
git add src/store.rs src/git.rs tests/store_git_test.rs
git commit -m "Add pull/push sync with configurable timeout to Store"
```

---

### Task 6: CLI commands — `init` and `clone`

**Files:**
- Modify: `src/cli.rs`
- Modify: `src/main.rs`
- Create: `tests/cli_init_clone_test.rs`

- [ ] **Step 1: Write failing tests for init and clone CLI commands**

Create `tests/cli_init_clone_test.rs`:

```rust
use assert_cmd::Command;
use tempfile::TempDir;

#[test]
fn test_init_creates_git_repo() {
    let dir = TempDir::new().unwrap();
    Command::cargo_bin("delilah").unwrap()
        .args(["init", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicates::str::contains("Initialized"));

    assert!(dir.path().join(".git").exists());
}

#[test]
fn test_init_with_remote() {
    let dir = TempDir::new().unwrap();
    Command::cargo_bin("delilah").unwrap()
        .args([
            "init",
            "--remote", "https://example.com/repo.git",
            "--data-dir", dir.path().to_str().unwrap(),
        ])
        .assert()
        .success();

    let repo = git2::Repository::open(dir.path()).unwrap();
    assert!(repo.find_remote("origin").is_ok());
}

#[test]
fn test_init_commits_existing_books() {
    let dir = TempDir::new().unwrap();

    // Add a book first (no git)
    Command::cargo_bin("delilah").unwrap()
        .args(["add", "Test Book", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Now init
    Command::cargo_bin("delilah").unwrap()
        .args(["init", "--data-dir", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Verify there's a commit with the book
    let repo = git2::Repository::open(dir.path()).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    assert!(head.message().unwrap().contains("Initial"));
}

#[test]
fn test_init_saves_data_dir_to_config() {
    let dir = TempDir::new().unwrap();
    let config_dir = TempDir::new().unwrap();
    let config_path = config_dir.path().join("config.yaml");

    Command::cargo_bin("delilah").unwrap()
        .args([
            "init",
            "--data-dir", dir.path().to_str().unwrap(),
            "--config", config_path.to_str().unwrap(),
        ])
        .assert()
        .success();

    let contents = std::fs::read_to_string(&config_path).unwrap();
    assert!(contents.contains(dir.path().to_str().unwrap()));
}

#[test]
fn test_clone_repo() {
    // Set up a source repo with a book
    let source_dir = TempDir::new().unwrap();
    Command::cargo_bin("delilah").unwrap()
        .args(["add", "Test Book", "--data-dir", source_dir.path().to_str().unwrap()])
        .assert()
        .success();
    Command::cargo_bin("delilah").unwrap()
        .args(["init", "--data-dir", source_dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Clone it
    let clone_dir = TempDir::new().unwrap();
    let config_dir = TempDir::new().unwrap();
    let config_path = config_dir.path().join("config.yaml");

    Command::cargo_bin("delilah").unwrap()
        .args([
            "clone",
            source_dir.path().to_str().unwrap(),
            "--data-dir", clone_dir.path().to_str().unwrap(),
            "--config", config_path.to_str().unwrap(),
        ])
        .assert()
        .success();

    // Verify the book exists in the clone
    Command::cargo_bin("delilah").unwrap()
        .args(["list", "--data-dir", clone_dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicates::str::contains("Test Book"));
}
```

- [ ] **Step 2: Run to verify they fail**

Run: `cargo test --test cli_init_clone_test`
Expected: FAIL — `init` and `clone` commands don't exist

- [ ] **Step 3: Add Init and Clone to cli.rs**

Add to the `Command` enum in `src/cli.rs`:

```rust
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
```

- [ ] **Step 4: Add `--config` flag and wire init/clone in main.rs**

Add to the `Cli` struct in `src/main.rs`:

```rust
    /// Path to config file
    #[arg(long, global = true)]
    config: Option<PathBuf>,
```

Update the data directory resolution in `main()` to use config:

```rust
    let config_path = cli.config.as_deref()
        .map(|p| p.to_path_buf())
        .or_else(|| delilah::config::default_config_path());
    let config = delilah::config::Config::load_from(config_path.as_deref())?;
    let data_dir = delilah::config::resolve_data_dir(cli.data_dir.as_deref(), &config);
```

Remove the `default_data_dir()` function since `resolve_data_dir` handles it now.

Add match arms for `Init` and `Clone`:

```rust
        delilah::cli::Command::Init { remote } => {
            std::fs::create_dir_all(&data_dir)?;
            let repo = delilah::git::GitRepo::init(&data_dir, remote.as_deref())?;

            // Commit existing files if any
            let entries = delilah::git::collect_existing_files(&data_dir)?;
            if !entries.is_empty() {
                let refs: Vec<&str> = entries.iter().map(|s| s.as_str()).collect();
                repo.stage_and_commit(&refs, "Initial commit")?;
            }

            // Save data_dir to config
            let mut save_config = config.clone();
            save_config.data_dir = Some(data_dir.clone());
            if let Some(path) = &config_path {
                save_config.save_to(path)?;
            }

            println!("Initialized Git repository in {}", data_dir.display());
            if remote.is_some() {
                println!("Remote 'origin' configured.");
            }
        }
        delilah::cli::Command::Clone { url } => {
            delilah::git::GitRepo::clone(&url, &data_dir)?;

            // Save data_dir to config
            let mut save_config = config.clone();
            save_config.data_dir = Some(data_dir.clone());
            if let Some(path) = &config_path {
                save_config.save_to(path)?;
            }

            // Rebuild cache from cloned data
            let store = delilah::store::Store::new(data_dir.clone());
            let cache = delilah::cache::Cache::new_memory()?;
            cache.rebuild(&store)?;
            let count = store.list_book_ids()?.len();
            println!("Cloned into {}", data_dir.display());
            println!("Cache rebuilt with {count} books");
        }
```

- [ ] **Step 5: Add `collect_existing_files` helper to git.rs**

Add to `src/git.rs`:

```rust
/// Collect all files in a directory as paths relative to the root, suitable for staging.
/// Excludes .git directory.
pub fn collect_existing_files(root: &Path) -> Result<Vec<String>> {
    let mut files = Vec::new();
    collect_files_recursive(root, root, &mut files)?;
    Ok(files)
}

fn collect_files_recursive(root: &Path, dir: &Path, files: &mut Vec<String>) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        if name == ".git" {
            continue;
        }
        if path.is_dir() {
            collect_files_recursive(root, &path, files)?;
        } else if let Ok(rel) = path.strip_prefix(root) {
            if let Some(s) = rel.to_str() {
                files.push(s.to_string());
            }
        }
    }
    Ok(())
}
```

Add `use std::fs;` and `use anyhow::Result;` imports if not already present at the top of `git.rs`.

- [ ] **Step 6: Update Store construction for init/clone commands**

The `Init` and `Clone` match arms need to construct `Store` *after* git init/clone, and the existing command arms need to use the config-resolved `data_dir`. Update `main()` so that `Store` and `Cache` construction happens after the early-return commands (init/clone), and the existing match arms construct Store with the sync timeout from config:

```rust
    let store = delilah::store::Store::new_with_sync_timeout(
        data_dir.clone(),
        config.git.sync_timeout_secs,
    );
```

- [ ] **Step 7: Run the new tests**

Run: `cargo test --test cli_init_clone_test`
Expected: all 5 tests PASS

- [ ] **Step 8: Run all tests**

Run: `cargo test`
Expected: all tests PASS

- [ ] **Step 9: Run clippy and fmt**

Run: `cargo clippy && cargo fmt -- --check`
Expected: no warnings, no formatting issues

- [ ] **Step 10: Commit**

```bash
git add src/cli.rs src/main.rs src/git.rs tests/cli_init_clone_test.rs
git commit -m "Add init and clone CLI commands with config persistence"
```

---

### Task 7: Update CLAUDE.md and README

**Files:**
- Modify: `CLAUDE.md`
- Modify: `README.md`

- [ ] **Step 1: Update CLAUDE.md**

Add `config.rs` and `git.rs` to the key modules list. Add `--config` flag to the data directory documentation.

- [ ] **Step 2: Update README.md**

Add a "Git Sync" section after "Quick Start":

```markdown
## Git Sync

Delilah can automatically version-control and sync your library via Git.

```bash
# Initialize a new library with Git
delilah init --remote git@github.com:you/library.git

# Or clone an existing library
delilah clone git@github.com:you/library.git

# That's it — every add, note, connect, and enrich auto-commits and pushes.
```
```

- [ ] **Step 3: Run all tests one final time**

Run: `cargo test`
Expected: all tests PASS

- [ ] **Step 4: Run clippy and fmt**

Run: `cargo clippy && cargo fmt -- --check`
Expected: clean

- [ ] **Step 5: Commit**

```bash
git add CLAUDE.md README.md
git commit -m "Update docs for Git integration feature"
```
