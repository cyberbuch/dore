#!/bin/bash
# Резервно копие на SurrealDB (ns/db doshop) — пълен dump като SurrealQL.
# Извършва се от контейнера с SurrealDB чрез `surreal export` (stdout).
# Променливи: SURREAL_CONTAINER (default dore-surreal-1), SURREAL_NS/DB/USER/PASS.
set -euo pipefail
cd "$(dirname "$0")/.."

OUT_DIR=backups
mkdir -p "$OUT_DIR"
STAMP=$(date '+%Y%m%d-%H%M%S')
OUT="$OUT_DIR/doshop-$STAMP.surql"

SURREAL_CT=${SURREAL_CONTAINER:-dore-surreal-1}
NS=${SURREAL_NS:-doshop}
DB=${SURREAL_DB:-doshop}
USER=${SURREAL_USER:-root}
PASS=${SURREAL_PASS:-root}

echo "--- backup: $OUT ---"
docker exec "$SURREAL_CT" /surreal export \
    -e http://127.0.0.1:8000 -u "$USER" -p "$PASS" --namespace "$NS" --database "$DB" - > "$OUT"

if [ ! -s "$OUT" ]; then
    echo "Празен backup — проверете контейнера и кредитите." >&2
    rm -f "$OUT"
    exit 1
fi

echo "Записани редове: $(grep -c 'CREATE\|DEFINE' "$OUT" || echo 0)"

# Запазваме последните 14 копия.
ls -1t "$OUT_DIR"/doshop-*.surql | tail -n +15 | xargs -r rm -f
echo "Готово (запазени са последните 14 копия)."
