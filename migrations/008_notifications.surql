-- Известия: предпочитания по канали, опашка от събития и мъртви писма.

DEFINE TABLE IF NOT EXISTS preference SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_preference_user ON preference FIELDS user_id, event_type, channel UNIQUE;

-- Опашка от събития (outbox): по един ред на събитие и канал.
DEFINE TABLE IF NOT EXISTS notification_event SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_nev_pending ON notification_event FIELDS status, next_attempt;

-- Писма, които не са изпратени след всички опити.
DEFINE TABLE IF NOT EXISTS dead_letter SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_dead_letter_created ON dead_letter FIELDS created_at;
