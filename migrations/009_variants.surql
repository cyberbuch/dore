-- Варианти на продукт (размер/цвят/SKU) — отделна таблица, за да може
-- резервацията на наличност да е атомарна (като при product).
-- price_cents = NONE означава „цената на продукта".

DEFINE TABLE IF NOT EXISTS variant SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_variant_product ON variant FIELDS product_id;
DEFINE INDEX IF NOT EXISTS idx_variant_sku ON variant FIELDS sku;
