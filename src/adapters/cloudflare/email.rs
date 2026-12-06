use worker::{Env, Result, SendEmailBuilder};

use crate::{adapters::cloudflare::store, domain::event::NotificationEnvelope};

pub(crate) async fn send_if_enabled(env: &Env, event: &NotificationEnvelope) -> Result<()> {
    if !event.payload.email_notification {
        store::set_email_status(env, &event.id, "skipped").await?;
        return Ok(());
    }
    let destination = match env.secret("NOTIFICATION_EMAIL_TO") {
        Ok(secret) if !secret.to_string().trim().is_empty() => secret.to_string(),
        _ => {
            store::set_email_status(env, &event.id, "skipped").await?;
            return Ok(());
        }
    };
    if matches!(
        store::email_status(env, &event.id).await?.as_deref(),
        Some("sent" | "skipped")
    ) {
        return Ok(());
    }
    let binding = env.send_email("EMAIL")?;
    let from = env.var("NOTIFICATION_FROM")?.to_string();
    let manager_origin = match event.payload.scope {
        crate::domain::event::Scope::Contact => env.var("CONTACT_MANAGER_URL")?.to_string(),
        crate::domain::event::Scope::Subscribe => env.var("SUBSCRIBE_MANAGER_URL")?.to_string(),
    };
    let action_url = format!(
        "{}{}",
        manager_origin.trim_end_matches('/'),
        event.payload.href
    );
    let html = format!(
        "<!doctype html><html lang=\"en\"><body><main><h1>{}</h1><p>{}</p><p><a href=\"{}\">Open in the manager</a></p></main></body></html>",
        escape_html(&event.payload.title),
        escape_html(&event.payload.body),
        escape_attribute(&action_url),
    );
    let text = format!(
        "{}\n\nOpen in the manager: {}",
        event.payload.body, action_url
    );
    let builder = SendEmailBuilder::builder(&from, &destination, &event.payload.title)
        .text(&text)
        .html(&html)
        .build();
    match binding.send_with_builder(&builder).await {
        Ok(_) => store::set_email_status(env, &event.id, "sent").await,
        Err(error) => {
            let _ = store::set_email_status(env, &event.id, "failed").await;
            Err(error.into())
        }
    }
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn escape_attribute(value: &str) -> String {
    escape_html(value)
}
