use laravel::prelude::*;
use laravel::view::View;
use serde_json::Value;

pub async fn index() -> View {
    let status: Option<Value> = tokio::fs::read_to_string("migration/status.json")
        .await
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok());

    view("port.status", data! { status })
}
