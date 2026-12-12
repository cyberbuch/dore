-- Плащания и идемпотентност на събитията на доставчика.
-- По един запис платежно намерение/сесия на поръчка (order_id е уникален).

DEFINE TABLE IF NOT EXISTS payment SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_payment_order ON payment FIELDS order_id UNIQUE;
DEFINE INDEX IF NOT EXISTS idx_payment_provider ON payment FIELDS provider, provider_intent_id;

DEFINE TABLE IF NOT EXISTS provider_event SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_provider_event ON provider_event FIELDS provider, event_id UNIQUE;
