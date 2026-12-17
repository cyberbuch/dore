use crate::components::common::{Alert, Button};
use crate::i18n::{self, tr};
use crate::models::{LoginResult, User, ROLE_USER};
use dioxus::prelude::*;

pub(crate) fn valid_email(email: &str) -> bool {
    let e = email.trim();
    e.len() >= 5 && e.contains('@') && e.contains('.')
}

#[server]
pub async fn register_user(
    email: String,
    password: String,
    name: Option<String>,
) -> Result<LoginResult, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::{sq, sq_opt};

    let email = email.trim().to_lowercase();
    if !valid_email(&email) {
        return Err(ServerFnError::new("err.invalid_email"));
    }
    if password.chars().count() < 6 {
        return Err(ServerFnError::new("err.password_short"));
    }
    // Rate limit: 5 регистрации/час на имейл + 100/час общо (анти-спам).
    if !crate::server::ratelimit::hit(
        &format!("register:{}", email),
        5,
        std::time::Duration::from_secs(3600),
    ) || !crate::server::ratelimit::hit(
        "register:*",
        100,
        std::time::Duration::from_secs(3600),
    ) {
        return Err(ServerFnError::new("err.too_many_attempts"));
    }

    let existing = query(&format!(
        "SELECT id FROM user WHERE email = {} LIMIT 1",
        sq(&email)
    ))
    .await
    .map_err(ServerFnError::new)?;
    if let Some(existing_user) = existing
        .first()
        .cloned()
        .and_then(|v| serde_json::from_value::<User>(v).ok())
    {
        // Guest запис от guest checkout — „ъпгрейд“ до пълноценен акаунт.
        if existing_user.role == crate::models::ROLE_GUEST {
            let hash = bcrypt::hash(&password, 12)
                .map_err(|_| ServerFnError::new("err.generic"))?;
            let uid = existing_user.id.clone().unwrap_or_default();
            query(&format!(
                "UPDATE user SET password_hash = {}, role = {}, name = {}, is_active = true WHERE id = type::record({})",
                crate::db_helpers::sq(&hash),
                sq(crate::models::ROLE_USER),
                sq_opt(&name),
                sq(&uid)
            ))
            .await
            .map_err(ServerFnError::new)?;
            let rows = query(&format!(
                "SELECT * FROM ONLY type::record({})",
                sq(&uid)
            ))
            .await
            .map_err(ServerFnError::new)?;
            let user: User = rows
                .first()
                .cloned()
                .and_then(|v| serde_json::from_value(v).ok())
                .ok_or_else(|| ServerFnError::new("err.generic"))?;
            let token = crate::server::session::issue(&uid).await?;
            return Ok(LoginResult {
                user,
                token,
                requires_totp: false,
            });
        }
        return Err(ServerFnError::new("err.email_taken"));
    }

    let hash = bcrypt::hash(&password, 12)
        .map_err(|_| ServerFnError::new("err.generic"))?;

    let sql = format!(
        "CREATE user SET email = {}, name = {}, password_hash = {}, role = {}, is_active = true",
        sq(&email),
        sq_opt(&name),
        crate::db_helpers::sq(&hash),
        sq(ROLE_USER)
    );
    let rows = query(&sql).await.map_err(ServerFnError::new)?;
    let user: User = rows
        .first()
        .cloned()
        .and_then(|v| serde_json::from_value(v).ok())
        .ok_or_else(|| ServerFnError::new("err.generic"))?;

    let uid = user.id.clone().unwrap_or_default();
    let token = crate::server::session::issue(&uid).await?;
    Ok(LoginResult {
        user,
        token,
        requires_totp: false,
    })
}

#[server]
async fn login_user(
    email: String,
    password: String,
    totp_code: Option<String>,
) -> Result<LoginResult, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let email = email.trim().to_lowercase();
    // Rate limit: 10 опита/15 мин на имейл + 300/15 мин общо (анти-brute-force).
    if !crate::server::ratelimit::hit(
        &format!("login:{}", email),
        10,
        std::time::Duration::from_secs(900),
    ) || !crate::server::ratelimit::hit(
        "login:*",
        300,
        std::time::Duration::from_secs(900),
    ) {
        return Err(ServerFnError::new("err.too_many_attempts"));
    }
    let rows = query(&format!(
        "SELECT * FROM user WHERE email = {} LIMIT 1",
        sq(&email)
    ))
    .await
    .map_err(ServerFnError::new)?;

    let user: User = match rows.first().cloned().and_then(|v| serde_json::from_value(v).ok()) {
        Some(u) => u,
        None => return Err(ServerFnError::new("err.invalid_credentials")),
    };

    if !user.is_active {
        return Err(ServerFnError::new("err.account_disabled"));
    }

    let hash = user
        .password_hash
        .as_deref()
        .ok_or_else(|| ServerFnError::new("err.invalid_credentials"))?;
    let ok = bcrypt::verify(&password, hash)
        .map_err(|_| ServerFnError::new("err.invalid_credentials"))?;
    if !ok {
        return Err(ServerFnError::new("err.invalid_credentials"));
    }

    // 2FA: при включена защита се изисква валиден еднократен код; без него
    // се връща requires_totp и се повторява логина с кода.
    if user.totp_enabled {
        let code_ok = user
            .totp_secret
            .as_deref()
            .map(|secret| {
                totp_code
                    .as_deref()
                    .map(|code| crate::server::totp::verify(secret, code))
                    .unwrap_or(false)
            })
            .unwrap_or(false);
        if !code_ok {
            return Ok(LoginResult {
                user,
                token: String::new(),
                requires_totp: true,
            });
        }
    }

    let uid = user.id.clone().unwrap_or_default();
    let token = crate::server::session::issue(&uid).await?;
    Ok(LoginResult {
        user,
        token,
        requires_totp: false,
    })
}

#[server]
pub async fn resume_session(token: String) -> Result<User, ServerFnError> {
    let user_id = crate::server::session::require_session(&token).await?;
    crate::server::guard::load_user(&user_id).await
}

#[server]
pub async fn logout_user(token: String) -> Result<(), ServerFnError> {
    crate::server::session::revoke(&token).await?;
    Ok(())
}

#[component]
pub fn Login() -> Element {
    i18n::subscribe();
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut totp_code = use_signal(String::new);
    let mut show_totp = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut loading = use_signal(|| false);
    let nav = use_navigator();

    let mut submit = move || {
        let e = email();
        let p = password();
        if e.trim().is_empty() || p.is_empty() {
            error.set(Some(i18n::t("err.validation").to_string()));
            return;
        }
        let code = totp_code();
        let code_opt = if code.trim().is_empty() { None } else { Some(code) };
        loading.set(true);
        error.set(None);
        spawn(async move {
            match login_user(e, p, code_opt).await {
                Ok(result) => {
                    loading.set(false);
                    if result.requires_totp {
                        show_totp.set(true);
                        return;
                    }
                    let is_guest = result.user.role == crate::models::ROLE_GUEST;
                    *crate::auth::SESSION_TOKEN.write() = Some(result.token);
                    *crate::auth::CURRENT_USER.write() = Some(result.user);
                    if !is_guest {
                        crate::cart::merge_local_cart().await;
                    }
                    nav.push(i18n::url("/"));
                }
                Err(err) => {
                    loading.set(false);
                    error.set(Some(tr(&err.to_string())));
                }
            }
        });
    };

    rsx! {
        div { class: "auth-wrap",
            div { class: "auth-card",
                h1 { {i18n::t("auth.login.title")} }
                p { class: "sub", {i18n::t("auth.login.sub")} }

                if let Some(err) = error().as_ref() {
                    Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                }

                div { class: "form-group",
                    label { class: "label", {i18n::t("auth.email")} }
                    input {
                        class: "input",
                        r#type: "email",
                        value: "{email}",
                        oninput: move |ev| email.set(ev.value()),
                    }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("auth.password")} }
                    input {
                        class: "input",
                        r#type: "password",
                        value: "{password}",
                        oninput: move |ev| password.set(ev.value()),
                        onkeydown: move |ev| { if ev.key() == Key::Enter { submit(); } },
                    }
                }
                if show_totp() {
                    div { class: "form-group",
                        label { class: "label", {i18n::t("auth.totp")} }
                        input {
                            class: "input",
                            r#type: "text",
                            inputmode: "numeric",
                            placeholder: "000000",
                            value: "{totp_code}",
                            oninput: move |ev| totp_code.set(ev.value()),
                            onkeydown: move |ev| { if ev.key() == Key::Enter { submit(); } },
                        }
                    }
                }

                div { class: "auth-alt", style: "margin-top: 0; margin-bottom: 12px;",
                    Link { to: i18n::url("/forgot-password"), {i18n::t("auth.forgot")} }
                }

                Button {
                    text: if loading() { i18n::t("auth.login.busy").to_string() } else { i18n::t("auth.login.action").to_string() },
                    onclick: move |_| submit(),
                    disabled: Some(loading()),
                    block: true,
                }

                div { class: "auth-alt",
                    {i18n::t("auth.no_account")}
                    " "
                    Link { to: i18n::url("/register"), {i18n::t("nav.register")} }
                }
            }
        }
    }
}

#[component]
pub fn Register() -> Element {
    i18n::subscribe();
    let mut name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut loading = use_signal(|| false);
    let nav = use_navigator();

    let mut submit = move || {
        let n = name();
        let e = email();
        let p = password();
        let c = confirm();
        if e.trim().is_empty() || p.is_empty() {
            error.set(Some(i18n::t("err.validation").to_string()));
            return;
        }
        if p != c {
            error.set(Some(i18n::t("err.password_mismatch").to_string()));
            return;
        }
        let name_opt = if n.trim().is_empty() { None } else { Some(n.trim().to_string()) };
        loading.set(true);
        error.set(None);
        spawn(async move {
            match register_user(e, p, name_opt).await {
                Ok(result) => {
                    loading.set(false);
                    let is_guest = result.user.role == crate::models::ROLE_GUEST;
                    *crate::auth::SESSION_TOKEN.write() = Some(result.token);
                    *crate::auth::CURRENT_USER.write() = Some(result.user);
                    if !is_guest {
                        crate::cart::merge_local_cart().await;
                    }
                    nav.push(i18n::url("/"));
                }
                Err(err) => {
                    loading.set(false);
                    error.set(Some(tr(&err.to_string())));
                }
            }
        });
    };

    rsx! {
        div { class: "auth-wrap",
            div { class: "auth-card",
                h1 { {i18n::t("auth.register.title")} }
                p { class: "sub", {i18n::t("auth.register.sub")} }

                if let Some(err) = error().as_ref() {
                    Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                }

                div { class: "form-group",
                    label { class: "label", {i18n::t("auth.name")} }
                    input {
                        class: "input",
                        r#type: "text",
                        value: "{name}",
                        oninput: move |ev| name.set(ev.value()),
                    }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("auth.email")} }
                    input {
                        class: "input",
                        r#type: "email",
                        value: "{email}",
                        oninput: move |ev| email.set(ev.value()),
                    }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("auth.password")} }
                    input {
                        class: "input",
                        r#type: "password",
                        value: "{password}",
                        oninput: move |ev| password.set(ev.value()),
                    }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("auth.confirm_password")} }
                    input {
                        class: "input",
                        r#type: "password",
                        value: "{confirm}",
                        oninput: move |ev| confirm.set(ev.value()),
                        onkeydown: move |ev| { if ev.key() == Key::Enter { submit(); } },
                    }
                }

                Button {
                    text: if loading() { i18n::t("auth.register.busy").to_string() } else { i18n::t("auth.register.action").to_string() },
                    onclick: move |_| submit(),
                    disabled: Some(loading()),
                    block: true,
                }

                div { class: "auth-alt",
                    {i18n::t("auth.have_account")}
                    " "
                    Link { to: i18n::url("/login"), {i18n::t("nav.login")} }
                }
            }
        }
    }
}
