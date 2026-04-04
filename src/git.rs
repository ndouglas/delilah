use anyhow::{Context, Result};
use std::fs;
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
        let statuses = self
            .repo
            .statuses(Some(&mut opts))
            .context("checking repo status")?;
        Ok(!statuses.is_empty())
    }

    /// Stage the given paths (relative to repo root) and create a commit.
    pub fn stage_and_commit(&self, paths: &[&str], message: &str) -> Result<()> {
        let mut index = self.repo.index().context("opening index")?;
        for path in paths {
            index
                .add_path(Path::new(path))
                .with_context(|| format!("staging {path}"))?;
        }
        index.write().context("writing index")?;

        let tree_oid = index.write_tree().context("writing tree")?;
        let tree = self.repo.find_tree(tree_oid).context("finding tree")?;

        let sig = self
            .repo
            .signature()
            .or_else(|_| git2::Signature::now("Delilah", "delilah@localhost"))
            .context("creating signature")?;

        let parent = self.repo.head().ok().and_then(|h| h.peel_to_commit().ok());
        let parents: Vec<&git2::Commit> = parent.iter().collect();

        self.repo
            .commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
            .context("creating commit")?;

        Ok(())
    }

    /// Stage file deletions (by removing from index) and commit.
    pub fn stage_deletion_and_commit(&self, paths: &[&str], message: &str) -> Result<()> {
        let mut index = self.repo.index().context("opening index")?;
        for path in paths {
            index
                .remove_path(Path::new(path))
                .with_context(|| format!("staging deletion of {path}"))?;
        }
        index.write().context("writing index")?;

        let tree_oid = index.write_tree().context("writing tree")?;
        let tree = self.repo.find_tree(tree_oid).context("finding tree")?;

        let sig = self
            .repo
            .signature()
            .or_else(|_| git2::Signature::now("Delilah", "delilah@localhost"))
            .context("creating signature")?;

        let parent = self.repo.head().ok().and_then(|h| h.peel_to_commit().ok());
        let parents: Vec<&git2::Commit> = parent.iter().collect();

        self.repo
            .commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
            .context("creating commit")?;

        Ok(())
    }

    /// Pull from remote using the git CLI. Uses --strategy-option theirs for LWW.
    pub fn pull(&self) -> Result<()> {
        let workdir = self
            .repo
            .workdir()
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
    /// Tries `git push` first; if that fails, retries with `--set-upstream origin HEAD`.
    #[allow(dead_code)]
    pub fn push(&self) -> Result<()> {
        let workdir = self
            .repo
            .workdir()
            .context("repo has no working directory")?;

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
}

/// Collect all files in a directory as paths relative to the root, suitable for staging.
/// Excludes the .git directory.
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
