//! VERT worker: heavy conversions that the browser can't do well.
//!
//! - POST /api/compress  video to a target file size (H.264 MP4, two-pass)
//! - POST /api/convert   office documents and PDF via LibreOffice and poppler
//! - GET  /health
//!
//! Auth: if WORKER_TOKEN is set, every /api request needs a matching X-Worker-Token
//! header. Without it the server only binds to loopback.
//! CORS: WORKER_CORS_ORIGINS is a comma-separated list of allowed browser origins.

mod convert;
mod video;

use anyhow::{bail, Result};
use axum::{
    extract::{DefaultBodyLimit, Multipart, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use clap::{Parser, Subcommand};
use std::{net::SocketAddr, path::PathBuf, sync::Arc};
use tower_http::cors::{AllowOrigin, CorsLayer};
use video::{compress_to_size, Job};

#[derive(Parser)]
#[command(version, about = "VERT worker: video size targets and office/PDF conversion")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Compress one video from the command line.
    Compress {
        input: PathBuf,
        output: PathBuf,
        #[arg(long)]
        target_mb: f64,
    },
    /// Run the HTTP server.
    Serve {
        #[arg(long, default_value = "127.0.0.1:8080")]
        bind: SocketAddr,
    },
}

#[derive(Clone)]
struct AppState {
    worker_token: Option<Arc<String>>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Compress { input, output, target_mb } => {
            let target_bytes = mb_to_bytes(target_mb)?;
            let outcome = compress_to_size(&Job { input, output: output.clone(), target_bytes }).await?;
            println!(
                "wrote {} ({} bytes, video {} kbit/s, {} attempt(s))",
                output.display(),
                outcome.output_bytes,
                outcome.video_kbps,
                outcome.attempts
            );
            Ok(())
        }
        Command::Serve { bind } => serve(bind).await,
    }
}

fn mb_to_bytes(target_mb: f64) -> Result<u64> {
    if !target_mb.is_finite() || target_mb <= 0.0 {
        bail!("target size must be a positive number of MB");
    }
    Ok((target_mb * 1_000_000.0) as u64)
}

async fn serve(bind: SocketAddr) -> Result<()> {
    let worker_token = std::env::var("WORKER_TOKEN").ok().filter(|t| !t.is_empty()).map(Arc::new);
    if worker_token.is_none() && !bind.ip().is_loopback() {
        bail!("refusing to listen on {bind} without WORKER_TOKEN set");
    }

    let origins: Vec<HeaderValue> = std::env::var("WORKER_CORS_ORIGINS")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter_map(|s| HeaderValue::from_str(s).ok())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::POST, Method::GET])
        .allow_headers([header::CONTENT_TYPE, header::HeaderName::from_static("x-worker-token")])
        .expose_headers([header::CONTENT_DISPOSITION]);

    let state = AppState { worker_token };
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/api/compress", post(compress))
        .route("/api/convert", post(convert_file))
        .layer(cors)
        .layer(DefaultBodyLimit::max(4 * 1024 * 1024 * 1024))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(bind).await?;
    println!("listening on http://{bind}");
    axum::serve(listener, app).await?;
    Ok(())
}

struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, self.1).into_response()
    }
}

fn bad(msg: impl Into<String>) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg.into())
}

fn internal(err: anyhow::Error) -> ApiError {
    ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("{err:#}"))
}

fn check_token(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    if let Some(expected) = &state.worker_token {
        let given = headers.get("x-worker-token").and_then(|v| v.to_str().ok()).unwrap_or("");
        if !constant_time_eq(given.as_bytes(), expected.as_bytes()) {
            return Err(ApiError(StatusCode::UNAUTHORIZED, "bad or missing X-Worker-Token".into()));
        }
    }
    Ok(())
}

/// Read the multipart body: the `file` part is written to `input`, and any text fields are returned.
async fn read_upload(
    multipart: &mut Multipart,
    input: &std::path::Path,
) -> Result<(bool, std::collections::HashMap<String, String>), ApiError> {
    let mut fields = std::collections::HashMap::new();
    let mut got_file = false;
    while let Some(mut field) = multipart.next_field().await.map_err(|e| bad(e.to_string()))? {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            let mut file = tokio::fs::File::create(input).await.map_err(|e| internal(e.into()))?;
            while let Some(chunk) = field.chunk().await.map_err(|e| bad(e.to_string()))? {
                tokio::io::AsyncWriteExt::write_all(&mut file, &chunk)
                    .await
                    .map_err(|e| internal(e.into()))?;
            }
            got_file = true;
        } else {
            let text = field.text().await.map_err(|e| bad(e.to_string()))?;
            fields.insert(name, text);
        }
    }
    Ok((got_file, fields))
}

async fn compress(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Response, ApiError> {
    check_token(&state, &headers)?;
    let work = tempfile::tempdir().map_err(|e| internal(e.into()))?;
    let input = work.path().join("input.bin");
    let output = work.path().join("output.mp4");

    let (got_file, fields) = read_upload(&mut multipart, &input).await?;
    if !got_file {
        return Err(bad("missing file field"));
    }
    let target_mb: f64 = fields
        .get("target_mb")
        .ok_or_else(|| bad("missing target_mb field"))?
        .trim()
        .parse()
        .map_err(|_| bad("target_mb must be a number"))?;
    let target_bytes = mb_to_bytes(target_mb).map_err(|e| bad(e.to_string()))?;

    compress_to_size(&Job { input, output: output.clone(), target_bytes })
        .await
        .map_err(|e| ApiError(StatusCode::UNPROCESSABLE_ENTITY, format!("{e:#}")))?;

    let bytes = tokio::fs::read(&output).await.map_err(|e| internal(e.into()))?;
    Ok(download(bytes, "video/mp4", "compressed.mp4"))
}

/// POST /api/convert with fields: file, output (extension, e.g. "pdf", "xlsx", "png").
/// Video to MP4 with a size target is handled by /api/compress.
async fn convert_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    multipart: Multipart,
) -> Result<Response, ApiError> {
    check_token(&state, &headers)?;
    let work = tempfile::tempdir().map_err(|e| internal(e.into()))?;

    // Keep the original extension, since LibreOffice and poppler pick the reader from it.
    // The client's filename is only used for its extension, and only if it's alphanumeric.
    let mut input_name = String::from("input.bin");
    let mut peek = multipart;
    let mut fields = std::collections::HashMap::new();
    let mut got_file = false;
    while let Some(mut field) = peek.next_field().await.map_err(|e| bad(e.to_string()))? {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            if let Some(ext) = field.file_name().and_then(safe_extension) {
                input_name = format!("input.{ext}");
            }
            let path = work.path().join(&input_name);
            let mut file = tokio::fs::File::create(&path).await.map_err(|e| internal(e.into()))?;
            while let Some(chunk) = field.chunk().await.map_err(|e| bad(e.to_string()))? {
                tokio::io::AsyncWriteExt::write_all(&mut file, &chunk)
                    .await
                    .map_err(|e| internal(e.into()))?;
            }
            got_file = true;
        } else {
            fields.insert(name, field.text().await.map_err(|e| bad(e.to_string()))?);
        }
    }
    if !got_file {
        return Err(bad("missing file field"));
    }
    let output_ext = fields
        .get("output")
        .map(|s| s.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| bad("missing output field"))?;
    let input = work.path().join(&input_name);

    let produced = convert::convert(&input, &output_ext, work.path())
        .await
        .map_err(|e| ApiError(StatusCode::UNPROCESSABLE_ENTITY, format!("{e:#}")))?;
    let mime = mime_for(&output_ext);
    let bytes = tokio::fs::read(&produced).await.map_err(|e| internal(e.into()))?;
    let filename = format!("converted.{output_ext}");
    Ok(download(bytes, mime, &filename))
}

fn safe_extension(name: &str) -> Option<String> {
    let ext = std::path::Path::new(name).extension()?.to_str()?.to_ascii_lowercase();
    if !ext.is_empty() && ext.len() <= 8 && ext.chars().all(|c| c.is_ascii_alphanumeric()) {
        Some(ext)
    } else {
        None
    }
}

fn mime_for(ext: &str) -> &'static str {
    match ext {
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" => "image/jpeg",
        "txt" | "csv" => "text/plain",
        "html" => "text/html",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "odt" => "application/vnd.oasis.opendocument.text",
        "ods" => "application/vnd.oasis.opendocument.spreadsheet",
        "odp" => "application/vnd.oasis.opendocument.presentation",
        _ => "application/octet-stream",
    }
}

fn download(bytes: Vec<u8>, mime: &'static str, filename: &str) -> Response {
    (
        [
            (header::CONTENT_TYPE, mime.to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{filename}\"")),
        ],
        bytes,
    )
        .into_response()
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}
