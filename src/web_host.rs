//! Hosting a Flux web app's build: the shared piece any Flux-backed app can
//! put behind its own Axum server (feature `http_server`; never in the
//! browser build).
//!
//! [`web_app_router`] serves a build directory (`index.html`, the hashed
//! `.wasm` and `.js` files, icons) with what makes a large Wasm app load
//! fast:
//!
//! - **Compression:** files [`precompress`]ed into `.br` and `.gz` siblings
//!   are sent instead of the original to browsers that accept them (Brotli
//!   makes a Wasm build several times smaller).
//! - **Caching:** files whose names carry a content hash never change, so
//!   browsers keep them for a year without asking again; `index.html` is
//!   always revalidated, so a new build is picked up on the next load.
//!   Revalidation answers `304 Not Modified`, which keeps the browser's
//!   compiled-Wasm cache.
//! - **Routes:** paths without a file get `index.html`, so the app's own
//!   routes work on reload.
//!
//! Apps add their routes beside it: `Router::new().route(...).merge(web_app_router(dist))`.

use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderValue, header};
use axum::middleware::{self, Next};
use axum::response::Response;
use tower_http::services::{ServeDir, ServeFile};

/// `Cache-Control` for a hashed file: a year, never revalidated.
pub const IMMUTABLE: &str = "public, max-age=31536000, immutable";
/// `Cache-Control` for `index.html`: always revalidated.
pub const REVALIDATE: &str = "no-cache";
/// `Cache-Control` for other files (icons, fonts without a hash).
pub const SHORT: &str = "public, max-age=3600";

/// Extensions worth compressing ahead of time.
const COMPRESSIBLE: &[&str] = &["wasm", "js", "mjs", "html", "css", "svg", "json", "txt", "map"];

/// Whether a file name carries a content hash: a dot-separated part of 16
/// or more hexadecimal digits (`main.05346bf50544398c03bb.js`,
/// `9c582677e93622041601.wasm`).
pub fn is_hashed(file_name: &str) -> bool {
    file_name.split('.').any(|part| part.len() >= 16 && part.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// The `Cache-Control` for a request path and the response's content type.
pub fn cache_control(path: &str, content_type: Option<&str>) -> &'static str {
    let name = path.rsplit('/').next().unwrap_or_default();
    if content_type.is_some_and(|kind| kind.starts_with("text/html")) || name.is_empty() { REVALIDATE }
    else if is_hashed(name) { IMMUTABLE }
    else { SHORT }
}

async fn headers(request: Request, next: Next) -> Response {
    let path = request.uri().path().to_owned();
    let mut response = next.run(request).await;
    if response.status().is_success() || response.status() == axum::http::StatusCode::NOT_MODIFIED {
        let kind = response.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).map(str::to_owned);
        let value = cache_control(&path, kind.as_deref());
        response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(value));
    }
    let headers = response.headers_mut();
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.entry(header::VARY).or_insert(HeaderValue::from_static("accept-encoding"));
    response
}

/// A router serving the web app built into `dist` (see the module docs).
pub fn web_app_router(dist: impl Into<PathBuf>) -> Router {
    let dist = dist.into();
    let index = ServeFile::new(dist.join("index.html")).precompressed_br().precompressed_gzip();
    let files = ServeDir::new(&dist).precompressed_br().precompressed_gzip().fallback(index);
    Router::new().fallback_service(files).layer(middleware::from_fn(headers))
}

/// Serve `router` on `address` until the process ends.
pub async fn serve(router: Router, address: SocketAddr) -> io::Result<()> {
    let listener = tokio_host::net::TcpListener::bind(address).await?;
    axum::serve(listener, router).await
}

/// How hard [`precompress`] works. On a 17.7 MB Wasm build, `Fast` writes
/// a 3.2 MB Brotli copy in seconds; `Best` a 2.8 MB one in minutes, worth
/// it once per production build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compression { Fast, Best }

/// Write `.br` and `.gz` copies of the compressible files under `dist`,
/// skipping copies that are already newer than their file, and copies that
/// would not be smaller. Returns how many copies were written.
pub fn precompress(dist: &Path, level: Compression) -> io::Result<usize> {
    let mut written = 0;
    let mut folders = vec![dist.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder)? {
            let path = entry?.path();
            if path.is_dir() { folders.push(path); continue; }
            let compressible = path.extension().and_then(|e| e.to_str()).is_some_and(|e| COMPRESSIBLE.contains(&e));
            if !compressible { continue; }
            for (suffix, compress) in [("br", brotli_bytes as fn(&[u8], Compression) -> io::Result<Vec<u8>>), ("gz", gzip_bytes)] {
                let target = PathBuf::from(format!("{}.{suffix}", path.display()));
                if is_fresh(&target, &path) { continue; }
                let original = std::fs::read(&path)?;
                let compressed = compress(&original, level)?;
                if compressed.len() < original.len() {
                    std::fs::write(&target, compressed)?;
                    written += 1;
                } else if target.exists() {
                    std::fs::remove_file(&target)?;
                }
            }
        }
    }
    Ok(written)
}

fn is_fresh(copy: &Path, original: &Path) -> bool {
    let modified = |path: &Path| std::fs::metadata(path).and_then(|m| m.modified()).ok();
    matches!((modified(copy), modified(original)), (Some(copy), Some(original)) if copy >= original)
}

fn brotli_bytes(bytes: &[u8], level: Compression) -> io::Result<Vec<u8>> {
    // Very large (unoptimized, debug) builds get a quick pass either way.
    let quality = match level { _ if bytes.len() > 32 * 1024 * 1024 => 5, Compression::Fast => 9, Compression::Best => 11 };
    let mut output = Vec::new();
    let params = brotli::enc::BrotliEncoderParams { quality, lgwin: 22, ..Default::default() };
    brotli::BrotliCompress(&mut &bytes[..], &mut output, &params)?;
    Ok(output)
}

fn gzip_bytes(bytes: &[u8], level: Compression) -> io::Result<Vec<u8>> {
    use std::io::Write;
    let level = match level { Compression::Fast => flate2::Compression::fast(), Compression::Best => flate2::Compression::default() };
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), level);
    encoder.write_all(bytes)?;
    encoder.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[test]
    fn hashed_files_are_kept_and_pages_revalidated() {
        assert_eq!(cache_control("/9c582677e93622041601.wasm", Some("application/wasm")), IMMUTABLE);
        assert_eq!(cache_control("/main.05346bf50544398c03bb.js", Some("text/javascript")), IMMUTABLE);
        assert_eq!(cache_control("/", Some("text/html")), REVALIDATE);
        assert_eq!(cache_control("/proposals", Some("text/html; charset=utf-8")), REVALIDATE);
        assert_eq!(cache_control("/icons/Home.png", Some("image/png")), SHORT);
        assert!(!is_hashed("deadbeef.js") && !is_hashed("index.html"));
    }

    fn dist() -> PathBuf {
        let dist = std::env::temp_dir().join(format!("flux-web-host-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dist);
        std::fs::create_dir_all(dist.join("icons")).unwrap();
        std::fs::write(dist.join("index.html"), "<!doctype html><title>App</title>".repeat(20)).unwrap();
        std::fs::write(dist.join("0123456789abcdef0123.wasm"), vec![7u8; 64 * 1024]).unwrap();
        std::fs::write(dist.join("icons/Home.png"), [137u8, 80, 78, 71]).unwrap();
        dist
    }

    async fn get(router: &Router, path: &str, encoding: Option<&str>) -> axum::response::Response {
        let mut request = Request::get(path);
        if let Some(encoding) = encoding { request = request.header(header::ACCEPT_ENCODING, encoding); }
        router.clone().oneshot(request.body(Body::empty()).unwrap()).await.unwrap()
    }

    #[test]
    fn serves_compressed_cached_files_and_the_app_shell() {
        let dist = dist();
        assert_eq!(precompress(&dist, Compression::Fast).unwrap(), 4, "the .wasm and index.html, in Brotli and gzip");
        assert_eq!(precompress(&dist, Compression::Best).unwrap(), 0, "fresh copies are kept");
        assert!(!dist.join("icons/Home.png.br").exists(), "images are not compressed");
        let router = web_app_router(&dist);
        tokio_host::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
            let wasm = get(&router, "/0123456789abcdef0123.wasm", Some("br, gzip")).await;
            assert_eq!(wasm.status(), StatusCode::OK);
            assert_eq!(wasm.headers()[header::CONTENT_ENCODING], "br");
            assert_eq!(wasm.headers()[header::CONTENT_TYPE], "application/wasm");
            assert_eq!(wasm.headers()[header::CACHE_CONTROL], IMMUTABLE);
            let plain = get(&router, "/0123456789abcdef0123.wasm", None).await;
            assert!(plain.headers().get(header::CONTENT_ENCODING).is_none());

            let route = get(&router, "/proposals?org=x", Some("gzip")).await;
            assert_eq!(route.status(), StatusCode::OK, "app routes get the shell");
            assert_eq!(route.headers()[header::CACHE_CONTROL], REVALIDATE);
            assert_eq!(route.headers()[header::CONTENT_ENCODING], "gzip");

            let icon = get(&router, "/icons/Home.png", None).await;
            assert_eq!(icon.headers()[header::CACHE_CONTROL], SHORT);
            assert_eq!(icon.headers()[header::X_CONTENT_TYPE_OPTIONS], "nosniff");

            let modified = wasm.headers()[header::LAST_MODIFIED].to_str().unwrap().to_owned();
            let again = router.clone().oneshot(Request::get("/0123456789abcdef0123.wasm").header(header::IF_MODIFIED_SINCE, modified)
                .body(Body::empty()).unwrap()).await.unwrap();
            assert_eq!(again.status(), StatusCode::NOT_MODIFIED, "revalidation keeps the browser's compiled code");
        });
        let _ = std::fs::remove_dir_all(&dist);
    }
}
