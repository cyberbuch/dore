#!/bin/bash
# Dev обновяване на контейнерите на проекта:
#   pull → build → up -d --remove-orphans → трие старите (dangling) образи.
# Всичко се записва в logs/updates.log (след всяко обновяване се вижда
# кои стари образи са изтрити и колко място е освободено).
set -euo pipefail
cd "$(dirname "$0")"

LOG_DIR=logs
LOG="$LOG_DIR/updates.log"
mkdir -p "$LOG_DIR"

{
    echo "===== $(date '+%Y-%m-%d %H:%M:%S') — обновяване на контейнерите (dev) ====="
    echo "--- docker compose pull ---"
    docker compose pull || true
    echo "--- docker compose up -d --build --remove-orphans ---"
    docker compose up -d --build --remove-orphans
    echo "--- спиране на старите контейнери (orphans) ---"
    docker compose ps -a --format '{{.Name}} {{.Status}}'
    echo "--- изтриване на старите dangling образи след обновяването ---"
    docker image prune -f
    echo "--- състояние на диска след обновяването ---"
    docker system df
    echo "===== край: $(date '+%Y-%m-%d %H:%M:%S') ====="
} 2>&1 | tee -a "$LOG"
