#!/usr/bin/env bash
# scripts/migrate-volumes.sh
#
# Run this from the repo root, BEFORE replacing docker-compose.yml /
# docker-compose.prod.yml with the updated versions that use explicit
# volume names (pmapp_dev_pgdata / pmapp_prod_pgdata).
#
# What it does, in order:
#   1. Checks all three orphaned volumes for real data, shows you counts.
#   2. Waits for you to tell it which one (if any) has your real data.
#   3. Dumps that one to pm_app_backup.sql.
#   4. Brings up NEW dev + prod stacks (empty, using the new compose
#      files) and imports the dump into both.
#   5. Verifies row counts in both new stacks.
#   6. Only after you explicitly confirm, deletes the three old orphaned
#      volumes. Nothing destructive happens without that confirmation.
#
# Safe to Ctrl-C at any point before step 6 — nothing is deleted until
# you explicitly type "yes" at the final prompt.

set -euo pipefail

OLD_VOLUMES=("jim-term-pm_pgdata" "jimcast-terminal-pm_pgdata" "pm-app_pgdata")
BACKUP_FILE="pm_app_backup.sql"

echo "=== Step 1: checking each old volume for real data ==="
echo

for vol in "${OLD_VOLUMES[@]}"; do
  if ! docker volume inspect "$vol" >/dev/null 2>&1; then
    echo "[$vol] does not exist, skipping"
    continue
  fi
  echo "--- $vol ---"
  docker run --rm \
    -e POSTGRES_PASSWORD=postgres \
    -v "$vol":/var/lib/postgresql/data \
    postgres:16-alpine \
    bash -c '
      docker-entrypoint.sh postgres &
      PID=$!
      for i in $(seq 1 20); do
        pg_isready -U postgres >/dev/null 2>&1 && break
        sleep 0.5
      done
      psql -U postgres -d pm_app -c "SELECT count(*) AS projects FROM projects;" 2>&1 || echo "  (no pm_app database / no projects table here)"
      kill $PID 2>/dev/null || true
      wait $PID 2>/dev/null || true
    ' 2>/dev/null || echo "  (container failed to start against this volume — likely empty/uninitialized)"
  echo
done

echo "=== Step 2: which volume has your real data? ==="
echo "Old volumes checked above: ${OLD_VOLUMES[*]}"
read -rp "Enter the volume name to back up (or leave blank to skip — no real data to migrate): " SOURCE_VOLUME

if [[ -z "$SOURCE_VOLUME" ]]; then
  echo "No source volume selected — skipping backup/restore, jumping to fresh setup."
else
  echo
  echo "=== Step 3: dumping $SOURCE_VOLUME to $BACKUP_FILE ==="
  docker run --rm -d --name pg-migrate-source \
    -e POSTGRES_PASSWORD=postgres \
    -v "$SOURCE_VOLUME":/var/lib/postgresql/data \
    postgres:16-alpine
  sleep 3
  docker exec -T pg-migrate-source pg_dump -U postgres -d pm_app \
    --no-owner --no-privileges \
    > "$BACKUP_FILE"
  docker stop pg-migrate-source >/dev/null
  echo "Backup written to $BACKUP_FILE ($(wc -l < "$BACKUP_FILE") lines)"
fi

echo
echo "=== Step 4: bringing up NEW dev stack (pmapp_dev_pgdata) ==="
echo "(make sure you've already replaced docker-compose.yml with the updated version before running this)"
docker compose up -d postgres

if [[ -n "$SOURCE_VOLUME" ]]; then
  echo "Waiting for new dev postgres to be healthy..."
  until [ "$(docker inspect -f '{{.State.Health.Status}}' dev_pmapp_postgres 2>/dev/null)" = "healthy" ]; do
    sleep 1
  done
  echo "Importing backup into dev..."
  docker compose exec -T postgres psql -U postgres -d pm_app < "$BACKUP_FILE"
fi

echo
echo "=== Step 5: bringing up NEW prod stack (pmapp_prod_pgdata) ==="
echo "(make sure you've already replaced docker-compose.prod.yml with the updated version before running this)"
docker compose -f docker-compose.prod.yml up -d postgres redis

if [[ -n "$SOURCE_VOLUME" ]]; then
  echo "Waiting for new prod postgres to be healthy..."
  until [ "$(docker inspect -f '{{.State.Health.Status}}' prod_pmapp_postgres 2>/dev/null)" = "healthy" ]; do
    sleep 1
  done
  echo "Importing backup into prod..."
  docker compose -f docker-compose.prod.yml exec -T postgres psql -U postgres -d pm_app < "$BACKUP_FILE"
fi

echo
echo "=== Step 6: verify ==="
echo "--- dev ---"
docker compose exec -T postgres psql -U postgres -d pm_app -c "SELECT count(*) FROM projects;" 2>&1 || echo "  (empty / no table yet — expected if no source volume was selected)"
echo "--- prod ---"
docker compose -f docker-compose.prod.yml exec -T postgres psql -U postgres -d pm_app -c "SELECT count(*) FROM projects;" 2>&1 || echo "  (empty / no table yet — expected if no source volume was selected)"

echo
echo "Now bring up the rest of prod (the backend):"
echo "  docker compose -f docker-compose.prod.yml up -d --build backend"
echo

echo "=== Step 7: cleanup old orphaned volumes ==="
echo "Old volumes to remove: ${OLD_VOLUMES[*]}"
echo "ONLY do this after confirming the counts above look right."
read -rp "Type 'yes' to permanently delete the old orphaned volumes, anything else to keep them for now: " CONFIRM

if [[ "$CONFIRM" == "yes" ]]; then
  for vol in "${OLD_VOLUMES[@]}"; do
    if docker volume inspect "$vol" >/dev/null 2>&1; then
      docker volume rm "$vol" && echo "Removed $vol"
    fi
  done
else
  echo "Skipped — old volumes left in place. Re-run this script's cleanup manually later with:"
  echo "  docker volume rm ${OLD_VOLUMES[*]}"
fi
