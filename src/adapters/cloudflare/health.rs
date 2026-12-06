use serde_json::json;
use worker::{Headers, Method, Request, Response, Result};

pub(crate) fn handle(request: &Request) -> Result<Option<Response>> {
    let path = request.path();
    if !matches!(
        path.as_str(),
        "/health" | "/health/ping" | "/health/version"
    ) {
        return Ok(None);
    }
    if request.method() != Method::Get && request.method() != Method::Head {
        return Ok(Some(Response::error("Method not allowed", 405)?));
    }
    let value = if path == "/health/version" {
        json!({"service":"worker-notifications","version":env!("CARGO_PKG_VERSION")})
    } else {
        json!({"service":"worker-notifications","status":"ok"})
    };
    let headers = Headers::new();
    headers.set("Cache-Control", "no-store, max-age=0")?;
    headers.set("X-Content-Type-Options", "nosniff")?;
    if request.method() == Method::Head {
        return Ok(Some(
            Response::builder()
                .with_status(200)
                .with_headers(headers)
                .empty(),
        ));
    }
    Ok(Some(
        Response::builder()
            .with_status(200)
            .with_headers(headers)
            .from_json(&value)?,
    ))
}
