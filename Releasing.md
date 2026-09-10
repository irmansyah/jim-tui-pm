# RELEASING.md — how to cut a release of pm-app

## 1. Version the workspace

Confirmed against the actual root `Cargo.toml`: it currently has no
`[workspace.package]` block, so crate versions aren't centrally tracked
today. Since nothing here is published to crates.io yet, that's fine —
the **git tag is the source of truth for the release version**, and you
can skip bumping any `Cargo.toml` version field for now. Just pick the
next tag following semver:

- **patch** (`v0.1.0` -> `v0.1.1`): bug fixes only (e.g. the
  cursor-movement, delete-confirmation, and task-detail fixes covered
  in this release — a patch).
- **minor** (`v0.1.0` -> `v0.2.0`): new features, backward compatible
  (e.g. adding due dates, search/filter from the backlog).
- **major** (`v0.x.y` -> `v1.0.0`): breaking API/DB schema changes.

If you later want `cargo publish` to work (see step 6) or just want
`cargo --version`-style output from `pm-tui`/`mypm` to mean something,
add this once to the root `Cargo.toml`:

```toml
[workspace.package]
version = "0.1.0"
```

then in each crate's own `Cargo.toml` (`crates/*/Cargo.toml`), replace
its `version = "..."` line with:

```toml
version.workspace = true
```

Optional — not required for the Docker/GitHub-Release flow below,
which only cares about the git tag.

## 2. Update the changelog

If you don't have a `CHANGELOG.md` yet, start one (Keep a Changelog
format is a reasonable default: https://keepachangelog.com). For this
release, the entry is roughly:

```markdown
## [0.1.1] - 2026-09-04
### Fixed
- Text input cursor can now move left/right (Home/End/Delete too) in
  every text-entry step.
- Deleting a project or task now requires confirmation (y/n modal).
- Added a full task detail view (`v` key) on both Kanban boards.
```

## 3. Tag and push

```bash
git add -A
git commit -m "Release v0.1.1"
git tag -a v0.1.1 -m "v0.1.1"
git push origin main --tags
```

Pushing the `v0.1.1` tag triggers `.github/workflows/release.yml`
(included alongside this file), which:
- builds `pm-tui` + `mypm` for Linux (x86_64 + aarch64), macOS
  (Intel + Apple Silicon), and Windows, and attaches the archives to a
  new GitHub Release for that tag,
- builds the backend Docker image and pushes it to
  `ghcr.io/<org>/<repo>/backend:0.1.1` and `:latest`.

## 4. Verify before/after tagging

Before tagging, locally:

```bash
cargo build --release --workspace   # 0 warnings, as CARRYFORWARD.md tracks
cargo test --workspace              # all tests passing
cargo clippy --workspace --all-targets -- -D warnings   # if you run clippy in CI
```

After the workflow completes, sanity-check the release:

```bash
# Docker image
docker run --rm ghcr.io/<org>/<repo>/backend:0.1.1 --help 2>&1 | head -1 || true
docker pull ghcr.io/<org>/<repo>/backend:0.1.1

# A downloaded binary
tar -xzf pm-app-x86_64-unknown-linux-gnu.tar.gz
./pm-tui --help 2>&1 | head -1 || true  # confirm it at least starts
```

## 5. Deploying the backend

```bash
# One-liner using the prebuilt image, pointed at your own Postgres/Redis:
docker run -d \
  -p 8080:8080 \
  -e DATABASE_URL=postgres://user:pass@your-postgres-host:5432/pmapp \
  -e REDIS_URL=redis://your-redis-host:6379 \
  ghcr.io/<org>/<repo>/backend:0.1.1

# Or the full stack (Postgres + Redis + backend) in one place:
docker compose -f docker-compose.prod.yml up -d
```

The backend applies migrations automatically on startup (see README),
so there's no separate migration step for a fresh database.

## 6. Distributing the TUI/CLI to end users

Options, roughly in order of effort:

- **GitHub Release binaries** (what the workflow already produces) —
  users download the archive for their platform, extract, run.
- **`cargo install`** — if you publish `cli`/`tui` to crates.io:
  ```bash
  cargo publish -p domain    # publish in dependency order:
  cargo publish -p application    # domain -> application -> infrastructure
  cargo publish -p infrastructure # -> client -> cli / tui
  cargo publish -p client
  cargo publish -p cli
  cargo publish -p tui
  ```
  then users run `cargo install pm-tui` / `cargo install mypm-cli`
  (crate names must be unique on crates.io — `mypm`/`pm-tui` may
  already be taken; check first with `cargo search <name>`).
- **Homebrew tap** (macOS/Linux) — once GitHub Release binaries exist,
  a simple tap formula can `curl` the right archive per-platform. Worth
  doing once you have real external users, not before.

## Notes / things to double check before your first real release

- The Dockerfile and release workflow above reference binary names
  `pm-backend`, `pm-tui`, and `mypm` per the README — verify these
  against the actual `[[bin]] name = "..."` (or default package name)
  in each crate's `Cargo.toml`, since I don't have those files.
- The `aarch64-unknown-linux-gnu` cross-compile job assumes `sqlx`'s
  compile-time query checking (if used) works offline via `.sqlx`
  query cache files, or that `DATABASE_URL` isn't required at compile
  time for `tui`/`cli` (it shouldn't be — only `backend` talks to
  Postgres directly). If `cargo build -p tui -p cli` compiles fine
  without a running database locally, the CI build will too.
- Update `CARRYFORWARD.md`'s "Current status" section after each
  release so it stays a living handoff doc, per its own instructions.
