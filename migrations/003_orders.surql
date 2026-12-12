-- Поръчки, купони и резервации на наличност.
-- Всички суми са в стотинки. Таблицата се казва `orders` (а не `order`),
-- защото ORDER е запазена дума в SurrealQL.

DEFINE TABLE IF NOT EXISTS coupon SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_coupon_code ON coupon FIELDS code UNIQUE;

DEFINE TABLE IF NOT EXISTS orders SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_orders_user ON orders FIELDS user_id;
DEFINE INDEX IF NOT EXISTS idx_orders_status ON orders FIELDS status;

DEFINE TABLE IF NOT EXISTS order_line SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_order_line_order ON order_line FIELDS order_id;

DEFINE TABLE IF NOT EXISTS stock_reservation SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_reservation_order ON stock_reservation FIELDS order_id;
DEFINE INDEX IF NOT EXISTS idx_reservation_product ON stock_reservation FIELDS product_id;
DEFINE INDEX IF NOT EXISTS idx_reservation_expires ON stock_reservation FIELDS expires_at;
