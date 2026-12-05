//! Immutable built-file snapshot; requests never become filesystem paths.

use super::AppError;
use axum::{
    Router,
    body::Bytes,
    extract::State,
    http::{StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::get,
};
use std::{collections::HashMap, fs, io, path::Path, sync::Arc};

type Files = Arc<HashMap<String, (&'static str, Bytes)>>;

pub(super) fn load() -> Result<Router, AppError> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../frontend/dist");
    let files = (|| {
        if fs::symlink_metadata(&root)?.file_type().is_symlink() {
            return Err(io::Error::other("build directory must not be a symlink"));
        }
        let mut files = HashMap::new();
        collect(&root, "", &mut files)?;
        let index = files
            .get("/index.html")
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "missing built index.html"))?;
        files.insert("/".to_owned(), index);
        Ok(files)
    })()
    .map_err(|source| AppError::Frontend { path: root, source })?;
    Ok(Router::new()
        .route("/", get(file))
        .route("/index.html", get(file))
        .route("/assets/{*path}", get(file))
        .with_state(Arc::new(files)))
}

fn collect(
    directory: &Path,
    prefix: &str,
    files: &mut HashMap<String, (&'static str, Bytes)>,
) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.starts_with('.')
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
        {
            continue;
        }
        let kind = entry.file_type()?;
        let url = format!("{prefix}/{name}");
        if kind.is_dir() {
            collect(&entry.path(), &url, files)?;
        } else if kind.is_file() {
            let mime = match entry.path().extension().and_then(|value| value.to_str()) {
                Some("html") => "text/html; charset=utf-8",
                Some("js" | "mjs") => "text/javascript; charset=utf-8",
                Some("css") => "text/css; charset=utf-8",
                Some("svg") => "image/svg+xml",
                Some("png") => "image/png",
                Some("jpg" | "jpeg") => "image/jpeg",
                Some("webp") => "image/webp",
                Some("ico") => "image/x-icon",
                Some("woff") => "font/woff",
                Some("woff2") => "font/woff2",
                _ => continue,
            };
            files.insert(url, (mime, Bytes::from(fs::read(entry.path())?)));
        }
    }
    Ok(())
}

async fn file(State(files): State<Files>, uri: Uri) -> Response {
    match files.get(uri.path()) {
        Some((mime, bytes)) => (
            [
                (header::CONTENT_TYPE, *mime),
                (header::CACHE_CONTROL, "no-cache"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            bytes.clone(),
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
