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
