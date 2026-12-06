use serde::Serialize;
use serde_json::json;
use worker::{Env, Headers, Method, Request, Response, Result};

use crate::{
    adapters::cloudflare::{
        health,
        store::{self, NotificationRecord},
    },
    domain::event::Scope,
};

#[derive(Serialize)]
struct NotificationListResponse {
    unread: u32,
    total: u32,
    notifications: Vec<NotificationRecord>,
}

pub(crate) async fn handle_request(request: Request, env: &Env) -> Result<Response> {
    if let Some(response) = health::handle(&request)? {
        return Ok(response);
    }
    let scope = match request.headers().get("X-Notification-Scope")?.as_deref() {
        Some("contact") => Scope::Contact,
        Some("subscribe") => Scope::Subscribe,
        _ => return json_response(json!({"error":"Not found"}), 404),
    };
    let path = request.path();
    let method = request.method();
    if path == "/internal/v1/notifications" && method == Method::Get {
        let url = request.url()?;
        let query = url.query_pairs().collect::<Vec<_>>();
        let requested = query
            .iter()
            .find(|(key, _)| key == "limit")
            .and_then(|(_, value)| value.parse::<u32>().ok())
            .unwrap_or(20)
            .clamp(1, 100);
        let offset = query
            .iter()
            .find(|(key, _)| key == "offset")
            .and_then(|(_, value)| value.parse::<u32>().ok())
            .unwrap_or(0)
            .min(1_000_000);
        let data = NotificationListResponse {
            unread: store::unread_count(env, scope).await?,
            total: store::total_count(env, scope).await?,
            notifications: store::list(env, scope, requested, offset).await?,
        };
        return json_response(data, 200);
    }
    if path == "/internal/v1/notifications/read-all" && method == Method::Post {
        store::mark_all_read(env, scope).await?;
        return json_response(json!({"ok":true}), 200);
    }
    if let Some(id) = path.strip_prefix("/internal/v1/notifications/") {
        if id.is_empty()
            || id.contains('/')
            || id.len() > 128
            || !id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return json_response(json!({"error":"Not found"}), 404);
        }
        if method == Method::Patch {
            store::mark_read(env, scope, id).await?;
            return match store::get(env, scope, id).await? {
                Some(record) => json_response(record, 200),
                None => json_response(json!({"error":"Not found"}), 404),
            };
        }
        if method == Method::Get {
            return match store::get(env, scope, id).await? {
                Some(record) => json_response(record, 200),
                None => json_response(json!({"error":"Not found"}), 404),
            };
        }
    }
    let headers = Headers::new();
    headers.set("Allow", "GET, PATCH, POST")?;
    Ok(Response::builder()
        .with_status(405)
        .with_headers(headers)
        .from_json(&json!({"error":"Method not allowed"}))?)
}

fn json_response<T: Serialize>(value: T, status: u16) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Cache-Control", "no-store, max-age=0")?;
    headers.set("X-Content-Type-Options", "nosniff")?;
    Ok(Response::builder()
        .with_status(status)
        .with_headers(headers)
        .from_json(&value)?)
}
