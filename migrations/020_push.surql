-- Web push абонаменти (ROADMAP Фаза 3) — браузърни устройства на
-- регистрирани потребители. Ключовете са тези на браузъра (p256dh/auth),
-- endpointът идентифицира абонамента (уникален).

DEFINE TABLE IF NOT EXISTS push_subscription SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS endpoint ON push_subscription TYPE string;
DEFINE FIELD IF NOT EXISTS p256dh ON push_subscription TYPE string;
DEFINE FIELD IF NOT EXISTS auth ON push_subscription TYPE string;
DEFINE FIELD IF NOT EXISTS user_id ON push_subscription TYPE option<record<user>>;
DEFINE FIELD IF NOT EXISTS created_at ON push_subscription TYPE datetime DEFAULT time::now();
DEFINE INDEX IF NOT EXISTS push_subscription_endpoint ON push_subscription FIELDS endpoint UNIQUE;
