use crate::components::common::{Alert, Button};
use crate::i18n::{self, tr};
use crate::models::{LoginResult, User, ROLE_USER};
use dioxus::prelude::*;

fn valid_email(email: &str) -> bool {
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

    let existing = query(&format!(
        "SELECT id FROM user WHERE email = {} LIMIT 1",
        sq(&email)
    ))
    .await
    .map_err(ServerFnError::new)?;
    if !existing.is_empty() {
        return Err(ServerFnError::new("err.email_taken"));
    }

    let hash = bcrypt::hash(&password, 12)
        .map_err(|_| ServerFnError::new("err.generic"))?;

    let sql = format!(
        "CREATE user SET email = {}, name = {}, password_hash = '{}', role = {}, is_active = true",
        sq(&email),
        sq_opt(&name),
        hash.replace('\\', "\\\\").replace('\'', "\\'"),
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
    Ok(LoginResult { user, token })
}

#[server]
async fn login_user(email: String, password: String) -> Result<LoginResult, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let email = email.trim().to_lowercase();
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

    let uid = user.id.clone().unwrap_or_default();
    let token = crate::server::session::issue(&uid).await?;
    Ok(LoginResult { user, token })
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
        loading.set(true);
        error.set(None);
        spawn(async move {
            match login_user(e, p).await {
                Ok(result) => {
                    loading.set(false);
                    *crate::auth::SESSION_TOKEN.write() = Some(result.token);
                    *crate::auth::CURRENT_USER.write() = Some(result.user);
                    nav.push("/");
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

                Button {
                    text: if loading() { i18n::t("auth.login.busy").to_string() } else { i18n::t("auth.login.action").to_string() },
                    onclick: move |_| submit(),
                    disabled: Some(loading()),
                    block: true,
                }

                div { class: "auth-alt",
                    {i18n::t("auth.no_account")}
                    " "
                    Link { to: "/register", {i18n::t("nav.register")} }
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
                    *crate::auth::SESSION_TOKEN.write() = Some(result.token);
                    *crate::auth::CURRENT_USER.write() = Some(result.user);
                    nav.push("/");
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
                    Link { to: "/login", {i18n::t("nav.login")} }
                }
            }
        }
    }
}
