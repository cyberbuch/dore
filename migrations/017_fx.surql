-- Мулти-валута (ROADMAP 2.8): ЕЦБ курсове на деня.
-- Записите в магазина остават в EUR; валутата на продажбата се показва
-- и се отчита по курса на деня (фактура: курс + евро-еквивалент).

DEFINE TABLE IF NOT EXISTS fx_rate SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_fx_rate_lookup ON fx_rate FIELDS currency_code, date;
