use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::json;

pub const REMEMBER_COOKIE: &str = "lsr_remember";

#[middleware]
pub async fn password_gate(request: Request, next: Next) -> laravel::Result<Response> {
    if is_open(&request) || is_unlocked(&request)? {
        return Ok(next.run(request).await);
    }

    if request.wants_json() || request.path().starts_with("/api/") {
        return Ok((StatusCode::UNAUTHORIZED, Json(json!({ "error": "Unauthorized" }))).into_response());
    }

    Ok(view("auth.password-gate", ()).into_response())
}

fn is_open(request: &Request) -> bool {
    let path = request.path();

    path == "/ls-auth-check"
        || path == "/payments/ly-personal-finance"
        || path.starts_with("/api/ly-finance")
}

fn is_unlocked(request: &Request) -> laravel::Result<bool> {
    let session = request.session()?;

    if session.get::<bool>("ls_auth") == Some(true) {
        return Ok(true);
    }

    if request.cookie(REMEMBER_COOKIE).as_deref() == Some("1") {
        session.put("ls_auth", true);

        return Ok(true);
    }

    Ok(false)
}
