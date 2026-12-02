use laravel::config::Section;
use laravel::cookie::Cookie;
use laravel::prelude::*;
use serde_json::json;

use crate::config::services::Gate;
use crate::http::middleware::REMEMBER_COOKIE;

#[laravel::input]
pub struct Attempt {
    password: Option<String>,
    #[serde(default)]
    remember: bool,
}

pub async fn store(gate: Section<Gate>, request: Request) -> laravel::Result<Response> {
    let attempt: Attempt = request.parse()?;

    if attempt.password.as_deref() != Some(gate.password.as_str()) {
        return Ok(Json(json!({ "ok": false })).into_response());
    }

    request.session()?.put("ls_auth", true);

    let response = Json(json!({ "ok": true })).into_response();

    if attempt.remember {
        return Ok(response.with_cookie(Cookie::new(REMEMBER_COOKIE, "1").max_age(30.days())));
    }

    Ok(response)
}
