-- Email маркетинг (ROADMAP 2.3): напомняне за изоставена количка,
-- newsletter и рожден ден — през опашката notification_event.

-- Стари редове без saved (преди 012) — попълваме, за да мине индексът.
UPDATE cart_item SET saved = false WHERE saved IS NONE OR saved IS NULL;

-- Сканирането на изоставени колички чете по актуалност.
DEFINE INDEX IF NOT EXISTS idx_cart_updated ON cart_item FIELDS updated_at;
