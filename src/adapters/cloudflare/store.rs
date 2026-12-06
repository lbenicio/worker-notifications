use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;
use worker::{D1Database, Env, Result};

use crate::domain::event::{NotificationEnvelope, Scope};

const DATABASE_BINDING: &str = "NOTIFICATIONS_DB";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct NotificationRecord {
    pub(crate) id: String,
    pub(crate) scope: String,
    pub(crate) kind: String,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) href: String,
    pub(crate) created_at: String,
    pub(crate) read_at: Option<String>,
    pub(crate) email_status: String,
}

pub(crate) fn database(env: &Env) -> Result<D1Database> {
    env.d1(DATABASE_BINDING)
}

pub(crate) async fn persist(env: &Env, event: &NotificationEnvelope) -> Result<()> {
    let db = database(env)?;
    let email_status = if event.payload.email_notification {
        "pending"
    } else {
        "skipped"
    };
    let result = db.prepare(
        "INSERT OR IGNORE INTO notifications (id, scope, kind, title, body, href, email_status) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    ).bind(&[
        JsValue::from_str(&event.id),
        JsValue::from_str(event.payload.scope.as_str()),
        JsValue::from_str(&event.payload.kind),
        JsValue::from_str(&event.payload.title),
        JsValue::from_str(&event.payload.body),
        JsValue::from_str(&event.payload.href),
        JsValue::from_str(email_status),
    ])?.run().await?;
    if !result.success() {
        return Err(worker::Error::RustError(
            "notification insert failed".into(),
        ));
    }
    Ok(())
}

pub(crate) async fn email_status(env: &Env, id: &str) -> Result<Option<String>> {
    database(env)?
        .prepare("SELECT email_status FROM notifications WHERE id = ?1")
        .bind(&[JsValue::from_str(id)])?
        .first::<String>(Some("email_status"))
        .await
}

pub(crate) async fn set_email_status(env: &Env, id: &str, status: &str) -> Result<()> {
    let result = database(env)?
        .prepare("UPDATE notifications SET email_status = ?1 WHERE id = ?2")
        .bind(&[JsValue::from_str(status), JsValue::from_str(id)])?
        .run()
        .await?;
    if !result.success() {
        return Err(worker::Error::RustError(
            "notification email status update failed".into(),
        ));
    }
    Ok(())
}

pub(crate) async fn unread_count(env: &Env, scope: Scope) -> Result<u32> {
    database(env)?
        .prepare("SELECT COUNT(*) AS count FROM notifications WHERE scope = ?1 AND read_at IS NULL")
        .bind(&[JsValue::from_str(scope.as_str())])?
        .first::<u32>(Some("count"))
        .await
        .map(|count| count.unwrap_or(0))
}

pub(crate) async fn total_count(env: &Env, scope: Scope) -> Result<u32> {
    database(env)?
        .prepare("SELECT COUNT(*) AS count FROM notifications WHERE scope = ?1")
        .bind(&[JsValue::from_str(scope.as_str())])?
        .first::<u32>(Some("count"))
        .await
        .map(|count| count.unwrap_or(0))
}

pub(crate) async fn list(
    env: &Env,
    scope: Scope,
    limit: u32,
    offset: u32,
) -> Result<Vec<NotificationRecord>> {
    database(env)?.prepare(
        "SELECT id, scope, kind, title, body, href, created_at, read_at, email_status FROM notifications WHERE scope = ?1 ORDER BY created_at DESC, id DESC LIMIT ?2 OFFSET ?3",
    ).bind(&[JsValue::from_str(scope.as_str()), JsValue::from_f64(limit as f64), JsValue::from_f64(offset as f64)])?
        .all().await?.results::<NotificationRecord>()
}

pub(crate) async fn get(env: &Env, scope: Scope, id: &str) -> Result<Option<NotificationRecord>> {
    database(env)?.prepare(
        "SELECT id, scope, kind, title, body, href, created_at, read_at, email_status FROM notifications WHERE scope = ?1 AND id = ?2",
    ).bind(&[JsValue::from_str(scope.as_str()), JsValue::from_str(id)])?
        .first::<NotificationRecord>(None).await
}

pub(crate) async fn mark_read(env: &Env, scope: Scope, id: &str) -> Result<()> {
    database(env)?.prepare(
        "UPDATE notifications SET read_at = COALESCE(read_at, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')) WHERE scope = ?1 AND id = ?2",
    ).bind(&[JsValue::from_str(scope.as_str()), JsValue::from_str(id)])?.run().await?;
    Ok(())
}

pub(crate) async fn mark_all_read(env: &Env, scope: Scope) -> Result<()> {
    database(env)?.prepare(
        "UPDATE notifications SET read_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE scope = ?1 AND read_at IS NULL",
    ).bind(&[JsValue::from_str(scope.as_str())])?.run().await?;
    Ok(())
}
