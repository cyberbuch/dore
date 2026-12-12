-- Категории и продукти.
-- Цените се съхраняват в стотинки (price_cents) — без float дрейф.
-- images е масив от URL-и; category_id е record id във формат category:key.

DEFINE TABLE IF NOT EXISTS category SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_category_name ON category FIELDS name UNIQUE;
DEFINE INDEX IF NOT EXISTS idx_category_slug ON category FIELDS slug UNIQUE;

DEFINE TABLE IF NOT EXISTS product SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_product_code ON product FIELDS code UNIQUE;
DEFINE INDEX IF NOT EXISTS idx_product_name ON product FIELDS name UNIQUE;
DEFINE INDEX IF NOT EXISTS idx_product_category ON product FIELDS category_id;
