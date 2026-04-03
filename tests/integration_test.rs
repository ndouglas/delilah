use assert_cmd::Command;
use tempfile::TempDir;
use std::fs;

#[test]
fn test_full_workflow() {
    let dir = TempDir::new().unwrap();
    let data = dir.path().to_str().unwrap();

    // 1. Add two books
    Command::cargo_bin("delilah").unwrap()
        .args(["add", "Structure and Interpretation of Computer Programs",
               "--author", "Abelson and Sussman",
               "--category", "system_design",
               "--data-dir", data])
        .assert().success();

    Command::cargo_bin("delilah").unwrap()
        .args(["add", "Crafting Interpreters",
               "--author", "Robert Nystrom",
               "--category", "projects",
               "--data-dir", data])
        .assert().success();

    // 2. List shows both
    Command::cargo_bin("delilah").unwrap()
        .args(["list", "--data-dir", data])
        .assert()
        .success()
        .stdout(predicates::str::contains("Structure and Interpretation"))
        .stdout(predicates::str::contains("Crafting Interpreters"));

    // 3. Add a connection
    Command::cargo_bin("delilah").unwrap()
        .args(["connect",
               "structure-and-interpretation-of-computer-programs",
               "crafting-interpreters",
               "--relationship", "leads_into",
               "--reason", "Theory before practice",
               "--data-dir", data])
        .assert().success();

    // 4. Add a note
    Command::cargo_bin("delilah").unwrap()
        .args(["note",
               "structure-and-interpretation-of-computer-programs",
               "The metacircular evaluator chapter is key",
               "--data-dir", data])
        .assert().success();

    // 5. Show displays connection and note
    Command::cargo_bin("delilah").unwrap()
        .args(["show", "structure-and-interpretation-of-computer-programs",
               "--data-dir", data])
        .assert()
        .success()
        .stdout(predicates::str::contains("crafting-interpreters"))
        .stdout(predicates::str::contains("metacircular evaluator"));

    // 6. Report shows stats
    Command::cargo_bin("delilah").unwrap()
        .args(["report", "--data-dir", data])
        .assert()
        .success()
        .stdout(predicates::str::contains("Total books: 2"));

    // 7. Export as blog post
    Command::cargo_bin("delilah").unwrap()
        .args(["export", "structure-and-interpretation-of-computer-programs",
               "--blog", "--data-dir", data])
        .assert()
        .success()
        .stdout(predicates::str::contains("---\ntitle:"));
}

#[test]
fn test_batch_import_from_markdown() {
    let dir = TempDir::new().unwrap();
    let data = dir.path().to_str().unwrap();

    // Create a markdown file in the temp dir
    let md_path = dir.path().join("books.testing.md");
    fs::write(&md_path, "# Testing\n- *Book Alpha*\n- *Book Beta*, by Jane Doe\n").unwrap();

    // Import it
    Command::cargo_bin("delilah").unwrap()
        .args(["import", md_path.to_str().unwrap(), "--data-dir", data])
        .assert()
        .success()
        .stdout(predicates::str::contains("Imported 2 books"));

    // Verify books exist
    Command::cargo_bin("delilah").unwrap()
        .args(["list", "--data-dir", data])
        .assert()
        .success()
        .stdout(predicates::str::contains("Book Alpha"))
        .stdout(predicates::str::contains("Book Beta"));
}
