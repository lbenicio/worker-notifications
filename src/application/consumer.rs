use worker::{Env, RawMessage, Result};

use crate::{
    adapters::cloudflare::{email::send_if_enabled, store},
    domain::event::NotificationEnvelope,
};

pub(crate) async fn process_message(message: &RawMessage, env: &Env) -> Result<()> {
    let envelope = match serde_wasm_bindgen::from_value::<NotificationEnvelope>(message.body()) {
        Ok(value) if value.validate() => value,
        _ => {
            return Err(worker::Error::RustError(
                "invalid notification event".into(),
            ))
        }
    };
    store::persist(env, &envelope).await?;
    send_if_enabled(env, &envelope).await
}
