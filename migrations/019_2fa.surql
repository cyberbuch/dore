-- 2FA (TOTP) за акаунтите в админката (ROADMAP Фаза 3).

DEFINE FIELD IF NOT EXISTS totp_secret ON user TYPE option<string>;
DEFINE FIELD IF NOT EXISTS totp_enabled ON user TYPE bool DEFAULT false;
