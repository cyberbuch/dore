-- GoShop initial schema.
-- Tables are SCHEMALESS for fast iteration; uniqueness is enforced with indexes.
-- Идентификаторите са SurrealDB record ids (table:key).

-- Потребители и сесии
DEFINE TABLE IF NOT EXISTS user SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_user_email ON user FIELDS email UNIQUE;

DEFINE TABLE IF NOT EXISTS session SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_session_token ON session FIELDS token UNIQUE;
DEFINE INDEX IF NOT EXISTS idx_session_expires ON session FIELDS expires_at;
