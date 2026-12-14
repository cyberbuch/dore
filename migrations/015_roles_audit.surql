-- Роли в админката и audit log (ROADMAP 2.5).
-- Ролите се пазят в user.role: admin | editor | stock | user | guest.

-- Действия на администраторите в админката.
DEFINE TABLE IF NOT EXISTS admin_action SCHEMALESS;
DEFINE INDEX IF NOT EXISTS idx_admin_action_created ON admin_action FIELDS created_at;
DEFINE INDEX IF NOT EXISTS idx_admin_action_user ON admin_action FIELDS user_id;
