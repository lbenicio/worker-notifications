use serde::{Deserialize, Serialize};

const MAX_EVENT_ID: usize = 128;
const MAX_TITLE: usize = 180;
const MAX_BODY: usize = 4000;
const MAX_HREF: usize = 512;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Scope {
    Contact,
    Subscribe,
}

impl Scope {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Contact => "contact",
            Self::Subscribe => "subscribe",
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct NotificationEnvelope {
    pub(crate) id: String,
    #[serde(rename = "type")]
    pub(crate) event_type: String,
    pub(crate) version: u16,
    pub(crate) payload: NotificationPayload,
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct NotificationPayload {
    pub(crate) scope: Scope,
    pub(crate) kind: String,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) href: String,
    #[serde(default)]
    pub(crate) email_notification: bool,
}

impl NotificationEnvelope {
    pub(crate) fn validate(&self) -> bool {
        let payload = &self.payload;
        self.event_type == "notification"
            && self.version == 1
            && !self.id.trim().is_empty()
            && self.id.len() <= MAX_EVENT_ID
            && self
                .id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
            && valid_text(&payload.kind, 64)
            && valid_text(&payload.title, MAX_TITLE)
            && valid_text(&payload.body, MAX_BODY)
            && valid_internal_href(&payload.href)
    }
}

fn valid_text(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.len() <= max && !value.chars().any(char::is_control)
}

fn valid_internal_href(value: &str) -> bool {
    value.starts_with('/')
        && !value.starts_with("//")
        && value.len() <= MAX_HREF
        && !value.chars().any(char::is_control)
}
