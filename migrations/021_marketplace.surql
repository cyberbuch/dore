-- Marketplace режим (ROADMAP Фаза 3): продавачи, атрибуция на продуктите и
-- на редовете на поръчките към продавач, статус на изплащане.

DEFINE TABLE IF NOT EXISTS seller SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_seller_slug ON seller FIELDS slug UNIQUE;
DEFINE INDEX IF NOT EXISTS idx_seller_user ON seller FIELDS user_id;
DEFINE INDEX IF NOT EXISTS idx_product_seller ON product FIELDS seller_id;
DEFINE INDEX IF NOT EXISTS idx_order_line_seller ON order_line FIELDS seller_id;
DEFINE INDEX IF NOT EXISTS idx_order_line_payout ON order_line FIELDS payout_status;
