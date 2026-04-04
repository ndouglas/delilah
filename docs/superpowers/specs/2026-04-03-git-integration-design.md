# Git Integration for Delilah

## Summary

Add Git-backed version control, sync, and backup to Delilah's YAML data directory. Every mutation (add, note, connect, enrich, delete, profile update) auto-commits and pushes. Before each mutation, Delilah pulls from remote if configured and enough time has elapsed. Conflicts are resolved with last-write-wins (remote wins). Two new CLI commands (`init`, `clone`) handle setup. A config file persists the data directory path.

## Goals

- **Sync across machines** via a remote Git repo
- **Version history** for all library changes
- **Backup** with push-to-remote as insurance
- **Seamless** — Git operations are automatic, not manual commands

## Config layer

New module: `src/config.rs`

Config file location: `~/.config/delilah/config.yaml` (overridable with `--config` flag).

```yaml
data_dir: /path/to/library-repo
git:
  sync_timeout_secs: 300
```

Resolution order for data directory:
1. `--data-dir` CLI flag
2. `--config` flag (custom config path) > default config path
3. `~/.config/delilah/config.yaml`
4. OS default (`~/.local/share/delilah/`)

## Git module

New module: `src/git.rs`

A `GitRepo` struct wrapping `git2::Repository`.

### Local operations (via `git2` crate)

- `init(data_dir, remote_url?)` — initialize repo, optionally add "origin" remote
- `clone(url, data_dir)` — clone into target path
- `stage_and_commit(paths, message)` — stage specific files and commit with auto-generated message (e.g. `"Update designing-data-intensive-applications"`)
- `has_remote()` — check if "origin" is configured
- `is_dirty()` — check for uncommitted changes

### Network operations (shelling out to `git` CLI)

- `pull()` — `git pull --strategy-option theirs` (last-write-wins on conflict)
- `push()` — `git push`

Rationale for hybrid approach: `git2` is excellent for local repo manipulation and conflict detection, but its network stack has well-known pain points with SSH agents, credential helpers, and proxy configs. Shelling out for push/pull sidesteps that entirely.

### Sync timeout

Config field `git.sync_timeout_secs` (default: 300). Before a mutation, if a remote exists and it has been longer than the timeout since the last pull, pull first. Tracked via in-memory timestamp.

## Store integration

`Store` gains an `Option<GitRepo>` field. On construction, if the data directory contains `.git`, it wraps the repo. If no `.git` exists, Git features are inert and Delilah works exactly as it does today.

### Mutation flow

```
save_book(id, book):
  1. If remote configured + timeout elapsed: pull (strategy-option theirs)
  2. Write YAML file (existing behavior)
  3. If Git enabled: stage + commit the changed file
  4. If remote configured: push
```

Same pattern for `delete_book` and `save_profile`. Read-only operations are unchanged.

This means CLI, MCP, and any future interface all get Git sync for free — it is a property of `Store`, not the caller.

### Error handling

- **Pull/push fails (network, auth):** Local write still succeeds. Error is surfaced to the caller (CLI prints warning, MCP returns warning in tool result). Local repo stays ahead of remote; next mutation retries.
- **Pull with conflicts:** Resolved automatically via `--strategy-option theirs` (remote wins). The local pre-pull state is recoverable from Git history.

## New CLI commands

### `delilah init [--remote <url>]`

- Initializes a Git repo in the data directory (creating the directory if needed)
- If `--remote` provided, adds it as "origin"
- Saves `data_dir` to config file
- Commits any existing YAML files as initial commit

### `delilah clone <url> [--data-dir <path>]`

- Clones the repo to the specified path (or default data directory)
- Saves `data_dir` to config file
- Rebuilds the SQLite cache from the cloned YAML files

No `delilah push`, `delilah pull`, or `delilah commit` commands. Sync is fully automatic. Users who need manual control use `git` directly in the data directory.

## Dependencies

- `git2` crate (with `bundled` feature) for local Git operations
- `git` CLI required on PATH for network operations (push/pull)

## Testing

- **`git2` local operations:** Tested with `tempfile` dirs (same pattern as existing tests). Init a repo, write files, verify commits exist.
- **Network operations:** Two local repos with a bare repo as intermediary remote. Verify push from one, pull from the other.
- **Store integration:** Verify that `save_book` in a Git-enabled Store results in a new commit.
- **Conflict/LWW:** Set up diverged repos, verify pull resolves with remote winning, local version recoverable from history.
- **Config:** Verify resolution order (flag > config file > default).
- **Inert mode:** Verify Delilah works unchanged when data directory has no `.git`.
