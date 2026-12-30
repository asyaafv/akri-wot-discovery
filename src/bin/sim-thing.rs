//! A SIMULATED Web of Things device: a pump with a made-up temperature.
//! Settings: SIM_NAME (default "pump-1") and PORT (default 8080).

use axum::{Json, Router, http::header, routing::get};
use serde_json::json;
use std::env::var;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let name = var("SIM_NAME").unwrap_or_else(|_| "pump-1".to_string());
    let port = var("PORT").unwrap_or_else(|_| "8080".to_string());
    let td = json!({
        "@context": "https://www.w3.org/2022/wot/td/v1.1",
        "id": format!("urn:example:{name}"),
        "title": format!("Simulated {name}"),
        "securityDefinitions": { "nosec_sc": { "scheme": "nosec" } },
        "security": "nosec_sc",
        "properties": { "temperature": {
            "type": "number", "unit": "degree Celsius", "readOnly": true,
            "forms": [{ "href": "/properties/temperature" }]
        }}
    })
    .to_string();
    let app = Router::new()
        .route(
            "/.well-known/wot",
            get(move || async move { ([(header::CONTENT_TYPE, "application/td+json")], td) }),
        )
        .route("/properties/temperature", get(|| async { Json(21.5) }));
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    println!("{name}: http://0.0.0.0:{port}/.well-known/wot");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let mut term =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).unwrap();
            term.recv().await;
        })
        .await
}
