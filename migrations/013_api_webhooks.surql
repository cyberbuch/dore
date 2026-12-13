-- Публичен REST API (API ключове) и изходящи webhooks (ROADMAP 2.2).

DEFINE TABLE IF NOT EXISTS api_key SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_api_key_hash ON api_key FIELDS key_hash UNIQUE;
DEFINE INDEX IF NOT EXISTS idx_api_key_active ON api_key FIELDS active;

DEFINE TABLE IF NOT EXISTS webhook_sub SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_webhook_sub_active ON webhook_sub FIELDS active;

DEFINE TABLE IF NOT EXISTS webhook_delivery SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_webhook_delivery_status ON webhook_delivery FIELDS status, next_attempt_at;
