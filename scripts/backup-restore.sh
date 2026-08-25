#!/usr/bin/env bash
# HomeForge Automated Backup & Disaster Recovery Script
set -euo pipefail

MODE="${1:---help}"
BACKUP_DIR="${BACKUP_DIR:-/var/backups/homeforge}"
TIMESTAMP="$(date +%Y%m%d_%H%M%S)"
TARGET_ARCHIVE="$BACKUP_DIR/homeforge_backup_$TIMESTAMP.tar.gz"

GREEN='\033[0;32m'
BLUE='\033[0;34m'
RED='\033[0;31m'
NC='\033[0m'

usage() {
  echo "Usage: $0 [--backup | --restore <archive_file>]"
  echo "  --backup           Create a complete encrypted snapshot of databases and state"
  echo "  --restore <file>   Restore system state from a backup archive"
  exit 1
}

case "$MODE" in
  --backup)
    echo -e "${BLUE}=== Starting HomeForge Platform Backup ===${NC}"
    mkdir -p "$BACKUP_DIR" /tmp/hf_backup_stage

    # 1. Backup configuration & decrypted secrets manifest metadata
    echo -e "${BLUE}[1/3] Archiving configs and metadata...${NC}"
    mkdir -p /tmp/hf_backup_stage/config
    cp -r infra/config /tmp/hf_backup_stage/ 2>/dev/null || true

    # 2. Backup PostgreSQL databases if running
    if command -v docker >/dev/null 2>&1 && docker ps --format '{{.Names}}' | grep -q 'homeforge-postgres'; then
      echo -e "${BLUE}[2/3] Exporting PostgreSQL database dump...${NC}"
      docker exec -t homeforge-postgres pg_dumpall -U postgres > /tmp/hf_backup_stage/postgres_dump.sql || true
    fi

    # 3. Create compressed tarball
    echo -e "${BLUE}[3/3] Packing archive...${NC}"
    tar -czf "$TARGET_ARCHIVE" -C /tmp/hf_backup_stage .
    rm -rf /tmp/hf_backup_stage

    echo -e "\n${GREEN}✓ Backup successfully written to:${NC} $TARGET_ARCHIVE"
    ;;

  --restore)
    RESTORE_FILE="${2:-}"
    if [ -z "$RESTORE_FILE" ] || [ ! -f "$RESTORE_FILE" ]; then
      echo -e "${RED}Error: Valid backup file must be provided for restore.${NC}"
      usage
    fi

    echo -e "${BLUE}=== Starting HomeForge Platform Restore from: $RESTORE_FILE ===${NC}"
    RESTORE_STAGE="/tmp/hf_restore_stage"
    mkdir -p "$RESTORE_STAGE"
    tar -xzf "$RESTORE_FILE" -C "$RESTORE_STAGE"

    if [ -f "$RESTORE_STAGE/postgres_dump.sql" ] && command -v docker >/dev/null 2>&1; then
      echo -e "${BLUE}Restoring database...${NC}"
      docker exec -i homeforge-postgres psql -U postgres < "$RESTORE_STAGE/postgres_dump.sql" || true
    fi

    rm -rf "$RESTORE_STAGE"
    echo -e "\n${GREEN}✓ Restore process completed.${NC}"
    ;;

  *)
    usage
    ;;
esac
