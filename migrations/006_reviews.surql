-- Рецензии на продукти (по една на потребител и продукт).

DEFINE TABLE IF NOT EXISTS review SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_review_product ON review FIELDS product_id;
DEFINE INDEX IF NOT EXISTS idx_review_user_product ON review FIELDS user_id, product_id UNIQUE;
