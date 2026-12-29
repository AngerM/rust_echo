use std::collections::HashMap;

use axum::{
    body::Bytes,
    http::{HeaderMap, Method, Uri},
    routing::any,
};
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize, Serialize)]
pub struct Echo {
    pub method: String,
    pub path: String,
    pub params: HashMap<String, Vec<String>>,
    pub headers: HashMap<String, String>,
    pub body: String,
    pub parsed: Value,
}

pub async fn echo(method: Method, uri: Uri, headers: HeaderMap, body: Bytes) -> Result<Response> {
    let body_str = std::str::from_utf8(&body).unwrap_or("").to_string();
    let parsed: Value = serde_json::from_str(&body_str).unwrap_or(Value::Null);

    let mut params: HashMap<String, Vec<String>> = HashMap::new();
    if let Some(query) = uri.query() {
        for (k, v) in form_urlencoded::parse(query.as_bytes()) {
            params
                .entry(k.into_owned())
                .or_default()
                .push(v.into_owned());
        }
    }

    let headers = headers
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
        .collect();

    let echoed = Echo {
        method: method.to_string(),
        path: uri.path().to_string(),
        params,
        headers,
        body: body_str,
        parsed,
    };

    format::json(echoed)
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/", any(echo))
        .add("/{*rest}", any(echo))
}
