-- RMA (връщане/рефбFUNCTION) заявки.
-- items е масив от { product_id, variant_id, quantity, unit_price_cents }.

DEFINE TABLE IF NOT EXISTS rma SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_rma_order ON rma FIELDS order_id;
DEFINE INDEX IF NOT EXISTS idx_rma_user ON rma FIELDS user_id;
DEFINE INDEX IF NOT EXISTS idx_rma_status ON rma FIELDS status;
