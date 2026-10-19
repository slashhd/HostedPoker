use super::{ApiState, error::ApiError};
use crate::auth::{MutationProof, SessionToken};
use axum::{
    extract::{ConnectInfo, Request},
    http::HeaderMap,
};
use std::net::{IpAddr, SocketAddr};

pub fn single<'a>(headers: &'a HeaderMap, name: &str) -> Result<Option<&'a str>, ApiError> {
    let mut values = headers.get_all(name).iter();
    let value = values.next();
    if values.next().is_some() {
        return Err(ApiError::invalid());
    }
    value
        .map(|value| value.to_str().map_err(|_| ApiError::invalid()))
        .transpose()
}

pub(super) fn token(
    headers: &HeaderMap,
    state: &ApiState,
) -> Result<Option<SessionToken>, ApiError> {
    policy_token(headers, &state.policy)
}

pub fn policy_token(
    headers: &HeaderMap,
    policy: &crate::auth::RequestPolicy,
) -> Result<Option<SessionToken>, ApiError> {
    let Some(cookies) = single(headers, "cookie")? else {
        return Ok(None);
    };
    if cookies.len() > 8192 {
        return Err(ApiError::invalid());
    }
    let clearing = policy.clear_cookie();
    let (name, _) = clearing.split_once('=').ok_or_else(ApiError::internal)?;
    let mut selected = None;
    for cookie in cookies.split(';') {
        let (key, value) = cookie
            .trim()
            .split_once('=')
            .ok_or_else(ApiError::invalid)?;
        if key == name {
            if selected.is_some() {
                return Err(ApiError::invalid());
            }
            selected = Some(SessionToken::parse(value)?);
        }
    }
    Ok(selected)
}

pub fn read(request: &Request) -> Result<(), ApiError> {
    if request.uri().query().is_some() {
        return Err(ApiError::invalid());
    }
    for header in [
        "origin",
        "content-type",
        "x-csrf-token",
        "authorization",
        "cookie",
    ] {
        single(request.headers(), header)?;
    }
    Ok(())
}

pub(super) fn peer(request: &Request) -> Result<IpAddr, ApiError> {
    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|peer| peer.0.ip())
        .ok_or_else(ApiError::internal)
}

pub(super) fn proof(request: &Request, state: &ApiState) -> Result<MutationProof, ApiError> {
    read(request)?;
    let headers = request.headers();
    let token = token(headers, state)?.ok_or_else(ApiError::unauthorized)?;
    let origin = single(headers, "origin")?.ok_or_else(ApiError::security)?;
    state.policy.check_origin(origin)?;
    let content = single(headers, "content-type")?.ok_or_else(ApiError::security)?;
    let csrf = single(headers, "x-csrf-token")?.ok_or_else(ApiError::security)?;
    if !matches!(
        content,
        "application/json" | "application/json; charset=utf-8"
    ) {
        return Err(ApiError::security());
    }
    Ok(MutationProof::new(token, [origin, content, csrf])?)
}
