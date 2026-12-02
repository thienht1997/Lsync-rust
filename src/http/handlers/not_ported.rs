use laravel::config::Section;
use laravel::http::Method;
use laravel::prelude::*;
use serde_json::json;

use crate::config::services::Legacy;

pub async fn show(legacy: Section<Legacy>, request: Request) -> Response {
    let origin = request.origin().to_string();
    let full_url = request.full_url().to_string();
    let path_and_query = full_url.strip_prefix(origin.as_str()).unwrap_or("/");
    let legacy_url = format!("{}{}", legacy.url.trim_end_matches('/'), path_and_query);

    if request.wants_json() || (request.method() != Method::GET && request.method() != Method::HEAD) {
        let body = Json(json!({ "message": "Not ported yet", "legacy_url": legacy_url }));

        return (StatusCode::NOT_FOUND, body).into_response();
    }

    view("port.missing", data! { path => request.path(), legacy_url })
        .with_status(StatusCode::NOT_FOUND)
        .into_response()
}
