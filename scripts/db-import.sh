#!/usr/bin/env bash
# db-import.sh — restore a pm_app backup file into dev or prod.
#
# Usage:
#   ./db-import.sh dev backups/pm_app_dev_20260906_150513.sql
#   ./db-import.sh prod backups/pm_app_prod_20260906_150513.sql
#
# Works with any file produced by db-export.sh. If the file was
# exported with --clean --if-exists (the default from db-export.sh),
# this replaces existing objects cleanly. Importing a plain/legacy dump
# into a non-empty database may show "already exists" / duplicate-key
# errors for the schema and any rows already present — harmless, psql
# continues past them, but prefer re-exporting with db-export.sh going
# forward to avoid the noise entirely.

set -euo pipefail

ENV="${1:-}"
FILE="${2:-}"

if [[ "$ENV" != "dev" && "$ENV" != "prod" ]] || [[ -z "$FILE" ]]; then
  echo "Usage: $0 <dev|prod> <backup_file.sql>"
  exit 1
fi

if [[ ! -f "$FILE" ]]; then
  echo "File not found: $FILE"
  exit 1
fi

if [[ "$ENV" == "dev" ]]; then
  COMPOSE_FILE="docker-compose.yml"
  DB_USER="postgres"
  DB_NAME="pm_app"
else
  COMPOSE_FILE="docker-compose.prod.yml"
  [[ -f .env.prod ]] && set -a && source .env.prod && set +a
  DB_USER="${POSTGRES_USER:-postgres}"
  DB_NAME="${POSTGRES_DB:-pm_app}"
fi

echo "About to import:"
echo "  file:  $FILE"
echo "  into:  $ENV ($DB_NAME via $COMPOSE_FILE)"
echo
read -rp "Continue? [y/N] " CONFIRM
if [[ "$CONFIRM" != "y" && "$CONFIRM" != "Y" ]]; then
  echo "Aborted — nothing changed."
  exit 0
fi

docker compose -f "$COMPOSE_FILE" exec -T postgres \
  psql -U "$DB_USER" -d "$DB_NAME" < "$FILE"

echo
echo "Verifying..."
docker compose -f "$COMPOSE_FILE" exec -T postgres \
  psql -U "$DB_USER" -d "$DB_NAME" \
  -c "SELECT count(*) AS projects FROM projects;" \
  -c "SELECT count(*) AS tasks FROM tasks;"
