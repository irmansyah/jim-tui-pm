# jim-tui-pm/justfile
#
# Daily flow:  just ship     (push this repo, then update + switch your Mac)
# Dev loop:    just stack, just backend, just tui

nix_cfg := env_var_or_default("NIXOS_CONFIG", env_var("HOME") + "/.config/nixos-config")
host    := "mane-mac"
token   := 'NIX_CONFIG="access-tokens = github.com=$(gh auth token)"'

default:
  just --list

# ---------- develop ----------

# Build everything exactly like CI does
build:
  cargo build --release --locked --workspace

test:
  cargo test --workspace --locked

lint:
  cargo clippy --workspace --all-targets --locked

# Postgres + Redis (colima must be running)
stack:
  docker compose up -d

stack-down:
  docker compose down

backend:
  cargo run --release -p backend

tui:
  cargo run --release -p tui

# ---------- ship to your Mac ----------

# Push this repo (the flake fetches from GitHub, so unpushed work isn't seen)
push:
  @test -z "$(git status --porcelain)" || { echo "Uncommitted changes: commit first."; exit 1; }
  git push

# Bump only jim-tui-pm-src in nixos-config
update:
  cd {{nix_cfg}} && {{token}} nix flake update jim-tui-pm-src

# Apply nixos-config (git add -A first: flakes ignore untracked files)
rebuild:
  git -C {{nix_cfg}} add -A
  cd {{nix_cfg}} && sudo {{token}} darwin-rebuild switch --flake .#{{host}}

# Update + rebuild without pushing
up: update rebuild

# Push, then update + rebuild
ship: push up
