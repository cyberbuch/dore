-- Възстановяване на парола по имейл: еднократни токени с краен срок.
DEFINE TABLE IF NOT EXISTS password_reset SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_password_reset_token ON password_reset FIELDS token UNIQUE;
DEFINE INDEX IF NOT EXISTS idx_password_reset_user ON password_reset FIELDS user_id;
