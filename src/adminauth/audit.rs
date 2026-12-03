use std::collections::HashSet;
use std::time::Instant;

use laravel::http::{Method, Next, middleware};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::adminauth;
use crate::models::{AdminAuditLog, AdminLoginLog, LoginLogStatus, SettingType, summarize_user_agent};
use crate::settings;

pub async fn record_login_log(
    request: &Request,
    admin_user_id: Option<i64>,
    username: &str,
    status: LoginLogStatus,
    reason: &str,
) {
    let ip = request.ip().to_string();
    let ua = request.header("user-agent").unwrap_or_default().to_owned();
    let reason_opt = if reason.is_empty() {
        None
    } else {
        Some(reason.to_owned())
    };

    let _ = create!(AdminLoginLog {
        admin_user_id,
        username: username.trim().to_lowercase(),
        status,
        reason: reason_opt,
        ip_address: Some(ip),
        device_name: summarize_user_agent(&ua),
        user_agent: Some(ua),
    })
    .await;
}

#[middleware]
pub async fn audit_logger(mut request: Request, next: Next) -> Response {
    let method = request.method().clone();
    if method == Method::GET || method == Method::HEAD || method == Method::OPTIONS {
        return next.run(request).await;
    }

    let admin_before = adminauth::current().await;
    let ip = request.ip().to_string();
    let ua = request.header("user-agent").unwrap_or_default().to_owned();
    let full = request.full_url();
    let origin = request.origin();
    let path_with_query = full.strip_prefix(&origin).unwrap_or_else(|| request.path()).to_owned();
    let plain_path = request.path().to_owned();

    let route_action = request
        .current_route()
        .map(|r| normalize_handler_name(r.handler()))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{method} {plain_path}"));

    let module = infer_module(&route_action, &plain_path);
    let payload = extract_redacted_payload(&mut request).await;

    let start = Instant::now();
    let response = next.run(request).await;
    let duration_ms = start.elapsed().as_millis() as i64;

    let admin = match adminauth::current().await {
        Some(a) => Some(a),
        None => admin_before,
    };

    let (admin_id, username) = match admin {
        Some(a) => (Some(a.id), a.username),
        None => (None, "guest".to_owned()),
    };

    let status_code = i32::from(response.status().as_u16());

    let _ = create!(AdminAuditLog {
        admin_user_id: admin_id,
        username,
        module,
        action: route_action,
        method: method.as_str().to_owned(),
        path: path_with_query,
        ip_address: Some(ip),
        user_agent: Some(ua),
        status_code,
        duration_ms,
        request_payload: payload,
    })
    .await;

    response
}

fn normalize_handler_name(handler: &str) -> String {
    let trimmed = handler
        .strip_prefix("app::http::handlers::")
        .or_else(|| handler.strip_prefix("crate::http::handlers::"))
        .unwrap_or(handler);
    trimmed.replace("::", ".")
}

fn infer_module(route_name: &str, path: &str) -> String {
    if let Some(trimmed) = route_name.strip_prefix("admin.")
        && let Some((module, _)) = trimmed.split_once('.')
        && !module.is_empty()
        && !module.contains(' ')
    {
        return module.to_owned();
    }

    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    if parts.len() >= 2 && parts[0] == "admin" {
        return parts[1].to_owned();
    }
    "system".to_owned()
}

async fn extract_redacted_payload(request: &mut Request) -> Option<String> {
    let ct = request.header("content-type").unwrap_or_default().to_ascii_lowercase();
    if ct.starts_with("multipart/form-data") {
        return Some(r#"{"_multipart":"file_upload_omitted"}"#.to_owned());
    }

    if request.load_input().await.is_err() {
        return None;
    }

    let bytes = request.content().filter(|b| !b.is_empty())?;
    let raw_map: Map<String, Value> = if let Ok(map) = serde_json::from_slice(bytes) {
        map
    } else {
        parse_urlencoded_map(bytes)?
    };

    if raw_map.is_empty() {
        return None;
    }

    let enc_keys = settings::encrypted_keys().await;
    let is_creating_secret = raw_map
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|t| t.eq_ignore_ascii_case("secret"))
        || raw_map
            .get("type")
            .and_then(|v| serde_json::from_value::<SettingType>(v.clone()).ok())
            == Some(SettingType::Secret);

    let sanitized = redact_map(&raw_map, &enc_keys, is_creating_secret);
    let mut encoded = serde_json::to_string(&sanitized).ok()?;
    if encoded.chars().count() > 4096 {
        let truncated: String = encoded.chars().take(4096).collect();
        encoded = format!("{truncated}...(truncated)");
    }
    Some(encoded)
}

fn parse_urlencoded_map(bytes: &[u8]) -> Option<Map<String, Value>> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut map = Map::new();
    for pair in text.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let key = decode_urlencoded(k);
        if key.is_empty() {
            continue;
        }
        let val = decode_urlencoded(v);
        map.insert(key, Value::String(val));
    }
    if map.is_empty() { None } else { Some(map) }
}

fn decode_urlencoded(input: &str) -> String {
    let mut out = Vec::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3])
                    && let Ok(byte) = u8::from_str_radix(hex_str, 16)
                {
                    out.push(byte);
                    i += 3;
                    continue;
                }
                out.push(bytes[i]);
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn is_sensitive_key(key: &str, encrypted_keys: &HashSet<String>, is_creating_secret: bool) -> bool {
    let lower = key.to_lowercase();
    if is_creating_secret && lower == "value" {
        return true;
    }
    if encrypted_keys.contains(&lower) {
        return true;
    }
    lower.contains("password")
        || lower.contains("secret")
        || lower.contains("token")
        || lower.contains("api_key")
        || lower.contains("apikey")
        || lower.contains("private_key")
        || lower.contains("access_key")
        || lower.contains("credential")
}

fn redact_map(
    input: &Map<String, Value>,
    encrypted_keys: &HashSet<String>,
    is_creating_secret: bool,
) -> Map<String, Value> {
    let mut out = Map::with_capacity(input.len());
    for (k, v) in input {
        if is_sensitive_key(k, encrypted_keys, is_creating_secret) {
            out.insert(k.clone(), Value::String("[REDACTED]".to_owned()));
        } else {
            out.insert(k.clone(), redact_value(v, encrypted_keys));
        }
    }
    out
}

fn redact_value(val: &Value, encrypted_keys: &HashSet<String>) -> Value {
    match val {
        Value::Object(map) => Value::Object(redact_map(map, encrypted_keys, false)),
        Value::Array(arr) => Value::Array(arr.iter().map(|elem| redact_value(elem, encrypted_keys)).collect()),
        other => other.clone(),
    }
}
