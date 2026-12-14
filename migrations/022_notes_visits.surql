-- 1.1: бележка на администратора за клиент (екран „Клиенти“).
DEFINE FIELD IF NOT EXISTS admin_note ON user TYPE option<string>;

-- 1.7: дневен брояч на посещенията на витрината — за конверсия на таблото.
DEFINE TABLE IF NOT EXISTS visit_day SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_visit_day_date ON visit_day FIELDS date UNIQUE;
