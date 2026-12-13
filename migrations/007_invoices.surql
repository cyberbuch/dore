-- Фактури (Б2Б), броячи за поредни номера и настройки на магазина.

DEFINE TABLE IF NOT EXISTS invoice SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_invoice_order ON invoice FIELDS order_id UNIQUE;
DEFINE INDEX IF NOT EXISTS idx_invoice_number ON invoice FIELDS number UNIQUE;

-- Брояч за поредни номера на фактури (ключ: invoice_<година>).
DEFINE TABLE IF NOT EXISTS counter SCHEMALESS;

-- Настройки на магазина (key/value): име, ЕИК, ДДС №, адрес и
-- параметри за НАП (e_shop_n, domain_name, e_shop_type).
DEFINE TABLE IF NOT EXISTS setting SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_setting_key ON setting FIELDS key UNIQUE;

-- ДДС ставка по подразбиране за съществуващите продукти (20%).
UPDATE product SET vat_rate = 20 WHERE vat_rate = NONE;
