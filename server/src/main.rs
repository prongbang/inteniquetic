mod tracker;

use std::{env, net::SocketAddr, path::PathBuf, sync::Arc};

use axum::{
    Router,
    extract::{Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use http::header::{self, HeaderName, HeaderValue};
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
};

/// Security headers applied to every response (static assets, SPA fallback,
/// and 404s alike). Doesn't touch `Cache-Control`, which is set separately
/// per-route below.
async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    headers.insert(
        header::STRICT_TRANSPORT_SECURITY,
        HeaderValue::from_static("max-age=31536000; includeSubDomains"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("https://prongbang.github.io"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; \
             script-src 'self' https://www.googletagmanager.com; \
             style-src 'self' 'unsafe-inline'; \
             img-src 'self' data: https://www.google-analytics.com https://www.googletagmanager.com; \
             font-src 'self' data:; \
             connect-src 'self' https://www.google-analytics.com https://*.google-analytics.com https://*.analytics.google.com https://www.googletagmanager.com; \
             object-src 'none'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'",
        ),
    );
    response
}

const MAX_DEALS_JSON_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Clone)]
struct ApiState {
    deals_path: Arc<PathBuf>,
}

fn resolve_deals_path(static_dir: &PathBuf) -> PathBuf {
    if let Ok(explicit) = env::var("DEALS_JSON_PATH") {
        if !explicit.trim().is_empty() {
            return PathBuf::from(explicit);
        }
    }
    let candidates = [
        static_dir.join("data/hdd-deals.json"),
        PathBuf::from("public/data/hdd-deals.json"),
        PathBuf::from("../public/data/hdd-deals.json"),
    ];
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .unwrap_or_else(|| static_dir.join("data/hdd-deals.json"))
}

async fn api_health() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))],
        r#"{"status":"ok"}"#,
    )
}

async fn api_hdd_deals(State(state): State<ApiState>) -> Response {
    let meta = match tokio::fs::metadata(state.deals_path.as_ref()).await {
        Ok(m) if m.is_file() && m.len() <= MAX_DEALS_JSON_BYTES => m,
        Ok(m) => {
            eprintln!("hdd-deals rejected: invalid file type or size ({} bytes)", m.len());
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                [(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))],
                r#"{"error":"deals unavailable"}"#,
            )
                .into_response();
        }
        Err(err) => {
            eprintln!("hdd-deals metadata error: {err}");
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                [(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))],
                r#"{"error":"deals unavailable"}"#,
            )
                .into_response();
        }
    };
    let _ = meta;

    let bytes = match tokio::fs::read(state.deals_path.as_ref()).await {
        Ok(b) => b,
        Err(err) => {
            eprintln!("hdd-deals read error: {err}");
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                [(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))],
                r#"{"error":"deals unavailable"}"#,
            )
                .into_response();
        }
    };

    if serde_json::from_slice::<serde_json::Value>(&bytes).is_err() {
        eprintln!("hdd-deals parse error: invalid JSON");
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            [(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))],
            r#"{"error":"deals unavailable"}"#,
        )
            .into_response();
    }

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("application/json")),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
        bytes,
    )
        .into_response()
}

#[tokio::main]
async fn main() {
    if matches!(
        env::args().nth(1).as_deref(),
        Some("sync-deals") | Some("--sync-deals")
    ) {
        if let Err(err) = tracker::run_sync().await {
            eprintln!("sync-deals failed: {err:#}");
            std::process::exit(1);
        }
        return;
    }

    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let static_dir: PathBuf = env::var("STATIC_DIR")
        .unwrap_or_else(|_| "dist".to_string())
        .into();

    let index_html = static_dir.join("index.html");
    let assets_dir = static_dir.join("assets");

    // Everything else falls back to index.html so client-side routing keeps
    // working on a hard refresh (equivalent to nginx's `try_files ... /index.html`).
    let spa_service = ServeDir::new(&static_dir).fallback(ServeFile::new(&index_html));

    // /assets/* is content-hashed by the build, so it's safe to cache forever.
    // No fallback here: a missing asset (e.g. a stale hashed filename after a
    // redeploy) must 404, not get served index.html with an immutable cache
    // header stuck on it. index.html itself is served through `spa_service`
    // below and never gets this header. The closure only applies the header
    // to successful responses, so the 404 case stays uncached too.
    let assets_service = ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            |response: &http::Response<_>| {
                response
                    .status()
                    .is_success()
                    .then(|| HeaderValue::from_static("public, max-age=31536000, immutable"))
            },
        ))
        .service(ServeDir::new(&assets_dir));

    let deals_path = resolve_deals_path(&static_dir);
    let api_state = ApiState {
        deals_path: Arc::new(deals_path),
    };

    let app = Router::new()
        .route("/api/health", get(api_health))
        .route("/api/hdd-deals", get(api_hdd_deals))
        .with_state(api_state)
        .nest_service("/assets", assets_service)
        .fallback_service(spa_service)
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(security_headers));

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|err| panic!("failed to bind {addr}: {err}"));

    println!(
        "listening on http://{addr} (serving {})",
        static_dir.display()
    );

    axum::serve(listener, app).await.unwrap();
}
