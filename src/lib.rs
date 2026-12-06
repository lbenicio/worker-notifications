mod adapters;
mod application;
mod domain;

use serde_json::Value;
use worker::{event, Context, Env, MessageBatch, MessageExt, Request, Response, Result};

use crate::application::{consumer::process_message, http::handle_request};

#[event(fetch)]
pub async fn fetch(request: Request, env: Env, _context: Context) -> Result<Response> {
    handle_request(request, &env).await
}

#[event(queue)]
pub async fn queue(batch: MessageBatch<Value>, env: Env, _context: Context) -> Result<()> {
    for message in batch.raw_iter() {
        if process_message(&message, &env).await.is_ok() {
            message.ack();
        } else {
            message.retry();
        }
    }
    Ok(())
}
