use crate::models::{Preference, ALL_EVENTS, CHANNEL_EMAIL, CHANNEL_LOG};
use dioxus::prelude::*;

fn preference_from(v: &serde_json::Value) -> Option<Preference> {
    Some(Preference {
        id: v.get("id")?.as_str()?.to_string(),
        user_id: v.get("user_id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        event_type: v
            .get("event_type")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        channel: v.get("channel").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        enabled: v.get("enabled").and_then(|x| x.as_bool()).unwrap_or(true),
    })
}

/// Списък с предпочитания на текущия потребител (липсващите = включени).
#[server]
pub async fn list_preferences(token: String) -> Result<Vec<Preference>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();

    let rows = query(&format!(
        "SELECT * FROM preference WHERE user_id = type::record({})",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let existing: Vec<Preference> = rows.iter().filter_map(preference_from).collect();

    let mut out = Vec::new();
    for (event, _) in ALL_EVENTS.iter() {
        for channel in [CHANNEL_EMAIL, CHANNEL_LOG] {
            let enabled = existing
                .iter()
                .find(|p| p.event_type == *event && p.channel == channel)
                .map(|p| p.enabled)
                .unwrap_or(true);
            out.push(Preference {
                id: String::new(),
                user_id: uid.clone(),
                event_type: (*event).to_string(),
                channel: channel.to_string(),
                enabled,
            });
        }
    }
    Ok(out)
}

/// Запазва предпочитанията (upsert по потребител + събитие + канал).
#[server]
pub async fn save_preferences(
    token: String,
    prefs: Vec<Preference>,
) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();

    let mut statements = Vec::new();
    for p in prefs.iter() {
        if !ALL_EVENTS.iter().any(|(e, _)| *e == p.event_type) {
            continue;
        }
        if p.channel != CHANNEL_EMAIL && p.channel != CHANNEL_LOG {
            continue;
        }
        statements.push(format!(
            "UPSERT preference:{} SET user_id = type::record({}), event_type = {}, \
             channel = {}, enabled = {}",
            format!(
                "{}_{}_{}",
                crate::models::record_key(&uid),
                p.event_type,
                p.channel
            ),
            sq(&uid),
            sq(&p.event_type),
            sq(&p.channel),
            p.enabled
        ));
    }
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;
    Ok(())
}
