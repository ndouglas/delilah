# Delilah

A personal library manager and reading advisor. Track your books, connect related reads, and enrich your library with AI-generated metadata — all from the command line or through an MCP server.

## Features

- **YAML-based storage** — each book is a human-readable file, no external database needed
- **Git sync** — auto-commit and push every change; sync your library across machines
- **Book graph** — connect books with relationships (prerequisite, complements, deepens, etc.)
- **AI enrichment** — generate summaries, difficulty ratings, and reading time estimates via the Claude API
- **Import/export** — bring in books from Markdown or Goodreads CSV; export as Hugo blog posts or BlueSky threads
- **MCP server** — expose your library to AI tools over the Model Context Protocol

## Install

```bash
git clone https://github.com/ndouglas/delilah.git
cd delilah
cargo build --release
```

The binary will be at `target/release/delilah`.

## Quick Start

```bash
# Add some books
delilah add "Designing Data-Intensive Applications" --author "Martin Kleppmann" --category system_design
delilah add "The Art of Game Design" --author "Jesse Schell" --category game_design

# Browse your library
delilah list
delilah list --category system_design
delilah search "data"
delilah show designing-data-intensive-applications

# Annotate and connect
delilah note designing-data-intensive-applications "Great chapter on replication"
delilah connect designing-data-intensive-applications the-art-of-game-design \
  --relationship complements --reason "Both explore systems thinking"

# Enrich with AI metadata (requires ANTHROPIC_API_KEY)
delilah enrich designing-data-intensive-applications

# Library overview
delilah report
```

## Git Sync

Delilah can automatically version-control and sync your library via Git.

```bash
# Initialize a new library with Git
delilah init --remote git@github.com:you/library.git

# Or clone an existing library
delilah clone git@github.com:you/library.git
```

Every add, note, connect, and enrich auto-commits and pushes. Conflicts are resolved with last-write-wins (the remote version wins, and the local version is preserved in Git history).

## MCP Server

Start the server over stdio for use with Claude or other MCP-compatible clients:

```bash
delilah serve
```

Exposes tools for reading (`delilah_list`, `delilah_search`, `delilah_show`) and writing (`delilah_add`, `delilah_add_note`, `delilah_add_connection`) to your library.
