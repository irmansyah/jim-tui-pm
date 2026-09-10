#!/usr/bin/env bash
# db-export.sh — dump the pm_app database from dev or prod to a
# timestamped backup file.
#
# Usage:
#   ./db-export.sh dev
#   ./db-export.sh prod
#
# Output goes to backups/pm_app_<env>_<YYYYMMDD_HHMMSS>.sql
#
# Uses --clean --if-exists so the resulting dump includes DROP
# statements before each CREATE — importing it later replaces existing
# objects cleanly instead of erroring with "already exists" /
# "duplicate key" noise, which is what you'd see re-importing a plain
# dump into a non-empty database.

set -euo pipefail

ENV="${1:-}"
if [[ "$ENV" != "dev" && "$ENV" != "prod" ]]; then
  echo "Usage: $0 <dev|prod>"
  exit 1
fi

APP_NAME="pm_app"
TIMESTAMP="$(date +%Y%m%d_%H%M%S)"
OUT_DIR="backups"
mkdir -p "$OUT_DIR"
OUT_FILE="${OUT_DIR}/${APP_NAME}_${ENV}_${TIMESTAMP}.sql"

if [[ "$ENV" == "dev" ]]; then
  COMPOSE_FILE="docker-compose.yml"
  DB_USER="postgres"
  DB_NAME="pm_app"
else
  COMPOSE_FILE="docker-compose.prod.yml"
  # Pick up a real .env if present (e.g. once prod moves off the
  # postgres/postgres dev default), otherwise fall back to the same
  # defaults docker-compose.prod.yml itself uses.
  [[ -f .env.prod ]] && set -a && source .env.prod && set +a
  DB_USER="${POSTGRES_USER:-postgres}"
  DB_NAME="${POSTGRES_DB:-pm_app}"
fi

echo "Exporting $ENV database ($DB_NAME) via $COMPOSE_FILE ..."
docker compose -f "$COMPOSE_FILE" exec -T postgres \
  pg_dump -U "$DB_USER" -d "$DB_NAME" \
  --no-owner --no-privileges \
  --clean --if-exists \
  > "$OUT_FILE"

LINES=$(wc -l < "$OUT_FILE")
echo "Done: $OUT_FILE ($LINES lines)"

if [[ "$LINES" -lt 10 ]]; then
  echo "WARNING: that's a suspiciously small dump — check $OUT_FILE before trusting it."
fi
