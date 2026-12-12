#!/bin/bash
# Stop DoShop dev processes (dx serve + SurrealDB) started from this project.

pkill -f "target/debug/doshop" 2>/dev/null
pkill -f "target/dx/doshop" 2>/dev/null
pkill -f "dx serve" 2>/dev/null
pkill -f "surreal start.*doshop_data.db" 2>/dev/null

echo "DoShop stopped."
