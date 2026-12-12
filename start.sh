#!/bin/bash
set -e

echo "--- DoShop Startup ---"

trap "kill 0" EXIT

export SURREAL_URL="${SURREAL_URL:-http://127.0.0.1:8002/sql}"
export SURREAL_NS="${SURREAL_NS:-doshop}"
export SURREAL_DB="${SURREAL_DB:-doshop}"
export SURREAL_USER="${SURREAL_USER:-root}"
export SURREAL_PASS="${SURREAL_PASS:-root}"

echo "1. Starting SurrealDB on 127.0.0.1:8002..."
if ! command -v surreal &> /dev/null; then
    echo "Error: surreal command not found. Please install SurrealDB."
    exit 1
fi

surreal start --log info --user root --pass root --bind 127.0.0.1:8002 file:doshop_data.db &

echo "Waiting for SurrealDB to initialize..."
for i in {1..30}; do
    if curl -s http://127.0.0.1:8002/health > /dev/null; then
        echo "SurrealDB is ready."
        break
    fi
    if [ $i -eq 30 ]; then
        echo "Error: SurrealDB failed to start."
        exit 1
    fi
    sleep 1
done

# Migrations and the default admin seed run automatically at server start (db::init).

echo "2. Starting Dioxus (dx serve) on http://localhost:8091..."
if ! command -v dx &> /dev/null; then
    echo "Error: dx command not found. Please install Dioxus CLI 0.7."
    exit 1
fi

dx serve --port 8091
