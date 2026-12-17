use axum::extract::Request;
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::config::constant_time_eq;

pub async fn enforce_loopback_host_and_origin(req: Request, next: Next) -> Response {
    if !is_loopback_host_header(req.headers()) {
        return (StatusCode::FORBIDDEN, "Forbidden non-loopback Host").into_response();
    }
    if !is_loopback_origin_header(req.headers()) {
        return (StatusCode::FORBIDDEN, "Forbidden non-loopback Origin").into_response();
    }
    next.run(req).await
}

fn is_loopback_host_header(headers: &HeaderMap) -> bool {
    let Some(raw) = headers.get(header::HOST).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    is_loopback_authority(raw.trim())
}

fn is_loopback_origin_header(headers: &HeaderMap) -> bool {
    let Some(raw) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        return true;
    };
    let trimmed = raw.trim();
    let without_scheme = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))
        .unwrap_or(trimmed);
    let authority = without_scheme.split('/').next().unwrap_or("");
    is_loopback_authority(authority)
}

fn is_loopback_authority(authority: &str) -> bool {
    let host = strip_port(authority);
    matches!(host.to_ascii_lowercase().as_str(), "127.0.0.1" | "localhost" | "[::1]")
}

fn strip_port(host_header: &str) -> &str {
    if host_header.starts_with('[') {
        return host_header
            .rfind(']')
            .map(|end| &host_header[..=end])
            .unwrap_or(host_header);
    }
    host_header
        .rsplit_once(':')
        .map(|(host, _port)| host)
        .unwrap_or(host_header)
}

pub(crate) fn is_authorized_bearer(headers: &HeaderMap, expected_token: &str) -> bool {
    let Some(auth) = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let Some(token) = auth.strip_prefix("Bearer ") else {
        return false;
    };
    constant_time_eq(token.trim().as_bytes(), expected_token.as_bytes())
}
