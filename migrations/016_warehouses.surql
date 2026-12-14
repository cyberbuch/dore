-- Мулти-склад (MSI), опростен (ROADMAP 2.6):
-- warehouse — складове; stock_level — наличност per (склад, продукт, вариант);
-- stock_transfer — трансфери между складове.
-- product.stock_quantity остава агрегатът (Σ stock_level.quantity) и се
-- поддържа синхронизиран от всички потоци.

DEFINE TABLE IF NOT EXISTS warehouse SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_warehouse_name ON warehouse FIELDS name;

DEFINE TABLE IF NOT EXISTS stock_level SCHEMALESS;
-- Бележка: композитен индекс с variant (NONE при продуктите) чупи
-- равенството по warehouse+product в SurrealDB — индексираме само двойката.
DEFINE INDEX IF NOT EXISTS idx_stock_level_wh ON stock_level FIELDS warehouse, product;

DEFINE TABLE IF NOT EXISTS stock_transfer SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_stock_transfer_created ON stock_transfer FIELDS created_at;
