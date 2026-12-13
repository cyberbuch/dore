-- Server-side количка за регистрирани потребители (гостите остават на localStorage).
-- Един ред = (user, product, variant); quantity се актуализира при sync.

DEFINE TABLE IF NOT EXISTS cart_item SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS user ON cart_item TYPE record<user>;
DEFINE FIELD IF NOT EXISTS product ON cart_item TYPE record<product>;
DEFINE FIELD IF NOT EXISTS variant ON cart_item TYPE option<record<variant>>;
DEFINE FIELD IF NOT EXISTS quantity ON cart_item TYPE int DEFAULT 1;
DEFINE FIELD IF NOT EXISTS updated_at ON cart_item TYPE datetime DEFAULT time::now();
DEFINE INDEX IF NOT EXISTS idx_cart_user_product ON cart_item COLUMNS user, product, variant UNIQUE;
DEFINE INDEX IF NOT EXISTS idx_cart_user ON cart_item COLUMNS user;
