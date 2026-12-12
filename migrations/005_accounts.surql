-- Адреси на потребители и списъци желания.

DEFINE TABLE IF NOT EXISTS address SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_address_user ON address FIELDS user_id;
DEFINE INDEX IF NOT EXISTS idx_address_user_default ON address FIELDS user_id, is_default;

DEFINE TABLE IF NOT EXISTS wishlist SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_wishlist_user_product ON wishlist FIELDS user_id, product_id UNIQUE;
