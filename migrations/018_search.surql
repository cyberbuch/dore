-- Full-text търсене по име на продукт (ROADMAP Фаза 3).
-- ngram(2,4) — частични съвпадения („тенис“ → „Тениска“); BM25 — ранжиране.

DEFINE ANALYZER IF NOT EXISTS product_search TOKENIZERS blank,class,camel,punct FILTERS lowercase,ngram(2,4);
DEFINE INDEX IF NOT EXISTS idx_product_name_search ON product FIELDS name FULLTEXT ANALYZER product_search BM25 HIGHLIGHTS;
