#!/bin/bash
# Възстановява базата от backup .surql — `surreal import` (UPSERT по id,
# т.е. презаписва съществуващите записи с тези от копието).
# ВНИМАНИЕ: записите, създадени СЛЕД копието, остават, но данните в
# съществуващите записи се заменят с тези от файла.
# Употреба: ./scripts/restore.sh backups/doshop-20260101-120000.surql
set -euo pipefail
cd "$(dirname "$0")/.."

FILE=${1:?Употреба: ./scripts/restore.sh <файл.surql>}
[ -f "$FILE" ] || { echo "Няма такъв файл: $FILE" >&2; exit 1; }

SURREAL_CT=${SURREAL_CONTAINER:-dore-surreal-1}
NS=${SURREAL_NS:-doshop}
DB=${SURREAL_DB:-doshop}
USER=${SURREAL_USER:-root}
PASS=${SURREAL_PASS:-root}

echo "--- restore от: $FILE ---"
# Схемата (DEFINE/OPTION) се пропуска — таблиците вече съществуват от
# миграциите на приложението; възстановяват само данните (INSERT, upsert).
DATA=$(mktemp)
grep -v -E '^(DEFINE|REMOVE|OPTION|INFO|USE)' "$FILE" > "$DATA"
docker cp "$DATA" "$SURREAL_CT":/tmp/doshop-restore.surql
rm -f "$DATA"
docker exec "$SURREAL_CT" /surreal import \
    -e http://127.0.0.1:8000 -u "$USER" -p "$PASS" --namespace "$NS" --database "$DB" /tmp/doshop-restore.surql
docker exec "$SURREAL_CT" rm -f /tmp/doshop-restore.surql
echo "Готово."
