use askama::Template;
use axum::{
    routing::get,
    response::{Html, IntoResponse},
    Json,
    Router,
};
use axum::extract::{DefaultBodyLimit, Multipart, Path};
use reqwest::header::AUTHORIZATION;
use tracing_subscriber::EnvFilter;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use axum::http::{HeaderMap, StatusCode};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::env;

use tracing::{info, warn, error};

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
struct BasisHealthResponse {
    listening: bool,
    visitors: u32,
    capacity: u32,
    sent: u64,
    recv: u64,
    current_time: String,
    start_time: String,
    version: String,
}

#[derive(Deserialize, Debug, Clone)]
struct LocaleDict {
    title: String,
    status_label: String,
    status_listening: String,
    status_stopped: String,
    players_label: String,
    version_label: String,
    sent_label: String,
    recv_label: String,
    start_time_label: String,
    current_time_label: String,
    loading: String,
    error_title: String,
    error_desc: String,
    upload_title: String,
    upload_desc: String,
    upload_account_label: String,
    upload_password_label: String,
    upload_kind_label: String,
    upload_kind_avatar: String,
    upload_kind_world: String,
    upload_kind_prop: String,
    upload_file_label: String,
    upload_bundle_password_label: String,
    upload_button: String,
    upload_working: String,
    upload_done: String,
    upload_failed: String,
    upload_challenge_rejected: String,
    upload_signin_rejected: String,
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    i18n: LocaleDict,
}

#[derive(Template)]
#[template(path = "card_inner.html")]
struct CardInnerTemplate {
    data: BasisHealthResponse,
    i18n: LocaleDict,
}

#[derive(Template)]
#[template(path = "error_inner.html")]
struct ErrorInnerTemplate {
    msg: String,
    i18n: LocaleDict,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Player {
    #[serde(rename = "netId")]
    net_id: u64,
    uuid: String,
    #[serde(rename = "displayName")]
    display_name: String,
    platform: String,
    position: [f32; 3],
}

#[derive(Deserialize, Debug)]
struct PlayersResponse {
    players: Vec<Player>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct World {
    #[serde(rename = "netId")]
    net_id: String,
    url: String,
    persistent: bool,
    #[serde(rename = "adminLocked")]
    admin_locked: bool,
    strategy: u32,
    name: Option<String>,
}

#[derive(Deserialize, Debug)]
struct WorldsResponse {
    worlds: Vec<World>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
struct LoadWorldPayload {
    url: String,
    password: Option<String>,
    persistent: bool,
    strategy: String,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
struct SwitchWorldPayload {
    url: String,
    password: Option<String>,
    persistent: bool,
    strategy: String,
    announce: Option<String>,
    delay: u32,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
struct AnnouncePayload {
    message: String,
}

#[derive(Template)]
#[template(path = "admin.html")]
struct AdminTemplate {
    i18n: LocaleDict,
}

#[derive(Template)]
#[template(path = "upload.html")]
struct UploadTemplate {
    i18n: LocaleDict,
}

#[derive(Deserialize)]
struct UploadChallengePayload {
    account: String,
}

#[derive(Deserialize)]
struct UploadVerifyPayload {
    account: String,
    nonce: String,
    proof: String,
}

#[derive(Template)]
#[template(path = "players_inner.html")]
struct PlayersInnerTemplate {
    players: Vec<Player>,
    i18n: LocaleDict,
}

#[derive(Template)]
#[template(path = "worlds_inner.html")]
struct WorldsInnerTemplate {
    worlds: Vec<World>,
    i18n: LocaleDict,
}

/// Self healthcheck for container health probes (the runtime image is
/// distroless: no shell, curl or wget). `app-server --healthcheck` sends
/// a plain HTTP GET to 127.0.0.1:$PORT/ and exits 0 on a 2xx response,
/// 1 on anything else (connection failure, timeout, non-2xx).
fn run_healthcheck() -> i32 {
    use std::io::{Read, Write};
    use std::time::Duration;

    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "4000".to_string())
        .parse()
        .unwrap_or(4000);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = match std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(2)) {
        Ok(s) => s,
        Err(_) => return 1,
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    if stream
        .write_all(b"GET / HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .is_err()
    {
        return 1;
    }
    let mut buf = [0u8; 128];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return 1,
    };
    let head = String::from_utf8_lossy(&buf[..n]);
    let status: Option<u16> = head
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok());
    match status {
        Some(code) if (200..300).contains(&code) => 0,
        _ => 1,
    }
}

#[tokio::main]
async fn main() {
    if env::args().any(|arg| arg == "--healthcheck") {
        std::process::exit(run_healthcheck());
    }

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("MarusansiBasisDashboard=info,tower_http=info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .init();
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([axum::http::Method::GET, axum::http::Method::POST, axum::http::Method::DELETE]);

    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "4000".to_string())
        .parse()
        .expect("PORT must be a valid number");

    let app = Router::new()
        .route("/", get(handle_index))
        .route("/api/health", get(handle_health))
        .route("/api/health/json", get(handle_health_json))
        .route("/admin", get(handle_admin))
        .route("/admin/players", get(handle_get_players))
        .route("/admin/worlds", get(handle_get_worlds))
        .route("/admin/worlds/load", axum::routing::post(handle_post_world_load))
        .route("/admin/worlds/switch", axum::routing::post(handle_switch_world))
        .route("/admin/worlds/clear", axum::routing::delete(handle_clear_worlds))
        .route("/admin/worlds/{net_id}", axum::routing::delete(handle_delete_world))
        .route("/admin/announce", axum::routing::post(handle_announce_all))
        .route("/admin/announce/{uuid}", axum::routing::post(handle_announce_user))
        .route("/upload", get(handle_upload_page))
        .route("/upload/challenge", axum::routing::post(handle_upload_challenge))
        .route("/upload/verify", axum::routing::post(handle_upload_verify))
        .route(
            "/upload",
            axum::routing::post(handle_upload)
                .layer(DefaultBodyLimit::max(upload_max_file_bytes() + 256 * 1024)),
        )
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    info!("🚀 Dashboard Server running on http://{}", addr);

    axum::serve(listener, app).await.unwrap();
}

fn get_locale(headers: &HeaderMap) -> LocaleDict {
    let accept_lang = headers
        .get("accept-language")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let toml_str = if accept_lang.contains("ja") {
        include_str!("../locales/ja.toml")
    } else {
        include_str!("../locales/en.toml")
    };

    toml::from_str(toml_str).unwrap()
}

async fn send_api_request<T: Serialize>(
    method: reqwest::Method,
    path: &str,
    body: Option<T>,
) -> Result<reqwest::Response, String> {
    let api_base = env::var("API_URL_BASE").unwrap_or_else(|_| "http://localhost:10667".to_string());
    let token = env::var("API_BEARER_TOKEN").unwrap_or_else(|_| "default_token".to_string());

    let client = reqwest::Client::new();
    let url = format!("{}{}", api_base, path);

    info!("Sending internal API request: {} {}", method, url);

    let mut req = client.request(method.clone(), &url)
        .header(AUTHORIZATION, format!("Bearer {}", token));

    if let Some(b) = body {
        req = req.json(&b);
    }

    let response = req.send().await.map_err(|e| {
        error!("Failed to send internal API request ({} {}): {}", method, url, e);
        e.to_string()
    })?;

    if !response.status().is_success() {
        warn!("Internal API ({} {}) responded with error status: {}", method, url, response.status());
    } else {
        info!("Internal API ({} {}) completed with status: {}", method, url, response.status());
    }

    Ok(response)
}

async fn fetch_health_data() -> Result<BasisHealthResponse, String> {
    let health_port = env::var("HEALTH_PORT").unwrap_or_else(|_| "10666".to_string());
    let health_host = env::var("HEALTH_HOST").unwrap_or_else(|_| "localhost".to_string());
    let api_url = format!("http://{}:{}/health", health_host, health_port);

    info!("Fetching health data from: {}", api_url);

    let response = reqwest::get(&api_url).await.map_err(|e| {
        error!("Failed to connect to health API ({}): {}", api_url, e);
        e.to_string()
    })?;

    if !response.status().is_success() {
        let err_msg = format!("Status: {}", response.status());
        warn!("Health API returned non-success status: {}", err_msg);
        return Err(err_msg);
    }

    let text = response.text().await.map_err(|e| {
        error!("Failed to read health API response string: {}", e);
        e.to_string()
    })?;

    let res_data = serde_json::from_str::<BasisHealthResponse>(&text).map_err(|e| {
        error!("JSON deserialization failed for health data. Raw text: [{}], Error: {}", text, e);
        e.to_string()
    })?;

    Ok(res_data)
}

async fn handle_index(headers: HeaderMap) -> Html<String> {
    let i18n = get_locale(&headers);
    Html(IndexTemplate { i18n }.render().unwrap())
}

async fn handle_health(headers: HeaderMap) -> Html<String> {
    let i18n = get_locale(&headers);

    let html_content = match fetch_health_data().await {
        Ok(res_data) => CardInnerTemplate { data: res_data, i18n }.render().unwrap(),
        Err(err_msg) => {
            warn!("Rendering error card template due to: {}", err_msg);
            ErrorInnerTemplate { msg: err_msg, i18n }.render().unwrap()
        }
    };

    Html(html_content)
}

async fn handle_health_json() -> impl IntoResponse {
    match fetch_health_data().await {
        Ok(res_data) => (StatusCode::OK, Json(res_data)).into_response(),
        Err(err_msg) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": err_msg })),
        ).into_response(),
    }
}

async fn handle_admin(headers: HeaderMap) -> Html<String> {
    let i18n = get_locale(&headers);
    Html(AdminTemplate { i18n }.render().unwrap())
}

async fn handle_get_players(headers: HeaderMap) -> impl IntoResponse {
    let i18n = get_locale(&headers);
    match send_api_request::<()>(reqwest::Method::GET, "/api/players", None).await {
        Ok(res) if res.status().is_success() => {
            let res_body = res.json::<PlayersResponse>().await.unwrap_or(PlayersResponse { players: vec![] });
            let players = res_body.players;
            Html(PlayersInnerTemplate { players, i18n }.render().unwrap()).into_response()
        }
        Ok(res) => {
            error!("Failed to get players. Backend status: {}", res.status());
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to fetch players").into_response()
        }
        Err(err) => {
            error!("Player list fetch threw system error: {}", err);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to fetch players").into_response()
        }
    }
}

async fn handle_get_worlds(headers: HeaderMap) -> impl IntoResponse {
    let i18n = get_locale(&headers);
    match send_api_request::<()>(reqwest::Method::GET, "/api/worlds", None).await {
        Ok(res) if res.status().is_success() => {
            let res_body = res.json::<WorldsResponse>().await.unwrap_or(WorldsResponse { worlds: vec![] });
            let worlds = res_body.worlds;
            Html(WorldsInnerTemplate { worlds, i18n }.render().unwrap()).into_response()
        }
        Ok(res) => {
            error!("Failed to get worlds. Backend status: {}", res.status());
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to fetch worlds").into_response()
        }
        Err(err) => {
            error!("World list fetch threw system error: {}", err);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to fetch worlds").into_response()
        }
    }
}

async fn handle_post_world_load(Json(payload): Json<LoadWorldPayload>) -> impl IntoResponse {
    info!("Triggering world load for URL: {}", payload.url);
    match send_api_request(reqwest::Method::POST, "/api/worlds", Some(payload)).await {
        Ok(res) if res.status().is_success() => StatusCode::OK,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn handle_delete_world(Path(net_id): Path<String>) -> impl IntoResponse {
    info!("Triggering world unload for ID: {}", net_id);
    match send_api_request::<()>(reqwest::Method::DELETE, &format!("/api/worlds/{}", net_id), None).await {
        Ok(res) if res.status().is_success() => StatusCode::OK,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn handle_clear_worlds() -> impl IntoResponse {
    info!("Triggering clear-all worlds command");
    match send_api_request::<()>(reqwest::Method::DELETE, "/api/worlds", None).await {
        Ok(res) if res.status().is_success() => StatusCode::OK,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn handle_switch_world(Json(payload): Json<SwitchWorldPayload>) -> impl IntoResponse {
    info!("Triggering world switch sync to URL: {} with delay: {}s", payload.url, payload.delay);
    match send_api_request(reqwest::Method::POST, "/api/worlds/switch", Some(payload)).await {
        Ok(res) if res.status().is_success() => StatusCode::OK,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn handle_announce_all(Json(payload): Json<AnnouncePayload>) -> impl IntoResponse {
    info!("Broadcasting global announcement: {}", payload.message);
    match send_api_request(reqwest::Method::POST, "/api/announce", Some(payload)).await {
        Ok(res) if res.status().is_success() => StatusCode::OK,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn handle_announce_user(Path(uuid): Path<String>, Json(payload): Json<AnnouncePayload>) -> impl IntoResponse {
    info!("Sending targeted announcement to user [{}]: {}", uuid, payload.message);
    match send_api_request(reqwest::Method::POST, &format!("/api/announce/{}", uuid), Some(payload)).await {
        Ok(res) if res.status().is_success() => StatusCode::OK,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

// ---------------------------------------------------------------------------
// Default-library upload (split web bridge)
//
// The browser only talks to this dashboard. The AccountServ authentication
// and the library write itself stay inside the Basis server process; this
// dashboard forwards the challenge to the server's internal bridge endpoint
// (guarded by a shared secret) and asks the bridge to verify the proof
// *before* any file moves: a successful verification returns a single-use
// upload ticket, and only then does this dashboard relay the file to
// Zipline and pass the returned URL plus the ticket to the bridge for
// registration. A failed sign-in therefore never leaves a file behind in
// storage. The dashboard also remembers the tickets it handed out and
// refuses uploads presenting any other ticket, so a forged ticket is
// rejected here before the relay as well. The password never leaves the
// browser: the page computes the AccountServ proof with WebCrypto.
//
// Configuration (environment variables):
//   BRIDGE_URL         base URL of the server-internal bridge,
//                      e.g. http://basis-server:18080 (default http://127.0.0.1:18080)
//   BRIDGE_SECRET      shared secret for the bridge (sent as X-Bridge-Secret)
//   ZIPLINE_URL        Zipline base URL, e.g. https://files.example.com
//   ZIPLINE_TOKEN      Zipline API token (never logged)
//   UPLOAD_MAX_FILE_MB maximum accepted .bee size in MiB (default 100)
// ---------------------------------------------------------------------------

const BRIDGE_SECRET_HEADER: &str = "X-Bridge-Secret";

fn bridge_base_url() -> String {
    env::var("BRIDGE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:18080".to_string())
        .trim()
        .trim_end_matches('/')
        .to_string()
}

fn bridge_secret() -> String {
    env::var("BRIDGE_SECRET").unwrap_or_default()
}

fn zipline_base_url() -> String {
    env::var("ZIPLINE_URL")
        .unwrap_or_default()
        .trim()
        .trim_end_matches('/')
        .to_string()
}

fn zipline_token() -> String {
    env::var("ZIPLINE_TOKEN").unwrap_or_default()
}

fn upload_max_file_bytes() -> usize {
    let mb: usize = env::var("UPLOAD_MAX_FILE_MB")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100);
    mb.clamp(1, 4096) * 1024 * 1024
}

fn json_error(status: StatusCode, message: &str) -> axum::response::Response {
    (
        status,
        Json(serde_json::json!({ "error": message })),
    )
        .into_response()
}

/// Passes a bridge response (status + JSON body) back to the browser as-is,
/// so the authentication outcome decided inside the server process reaches
/// the page unchanged.
async fn passthrough_bridge_response(response: reqwest::Response) -> axum::response::Response {
    let status = StatusCode::from_u16(response.status().as_u16())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    let text = response.text().await.unwrap_or_default();
    let value: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|_| serde_json::json!({ "error": text }));
    (status, Json(value)).into_response()
}

async fn handle_upload_page(headers: HeaderMap) -> Html<String> {
    let i18n = get_locale(&headers);
    Html(UploadTemplate { i18n }.render().unwrap())
}

async fn handle_upload_challenge(
    Json(payload): Json<UploadChallengePayload>,
) -> impl IntoResponse {
    let client = reqwest::Client::new();
    let url = format!("{}/internal/challenge", bridge_base_url());
    let result = client
        .post(&url)
        .header(BRIDGE_SECRET_HEADER, bridge_secret())
        .json(&serde_json::json!({ "account": payload.account }))
        .send()
        .await;
    match result {
        Ok(response) => passthrough_bridge_response(response).await,
        Err(e) => {
            error!("Failed to reach the internal bridge for a challenge: {}", e);
            json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable.")
        }
    }
}

/// Tickets this dashboard obtained from the bridge via /upload/verify and
/// handed to a browser. An upload must present one of these; anything else
/// (a forged or replayed ticket) is refused before the file relay. Entries
/// are removed on use, and stale entries are pruned opportunistically —
/// the bridge enforces its own ticket lifetime regardless, so this set is
/// only a pre-relay filter, never the authority.
static ISSUED_TICKETS: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<String, std::time::Instant>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));

fn remember_issued_ticket(ticket: &str) {
    if let Ok(mut tickets) = ISSUED_TICKETS.lock() {
        let now = std::time::Instant::now();
        tickets.retain(|_, issued| now.duration_since(*issued).as_secs() < 24 * 60 * 60);
        tickets.insert(ticket.to_string(), now);
    }
}

/// Removes the ticket from the issued set; true only if this dashboard
/// really handed it out and it has not been spent here yet.
fn consume_issued_ticket(ticket: &str) -> bool {
    if ticket.is_empty() {
        return false;
    }
    if let Ok(mut tickets) = ISSUED_TICKETS.lock() {
        return tickets.remove(ticket).is_some();
    }
    false
}

async fn handle_upload_verify(Json(payload): Json<UploadVerifyPayload>) -> impl IntoResponse {
    let client = reqwest::Client::new();
    let url = format!("{}/internal/verify", bridge_base_url());
    let result = client
        .post(&url)
        .header(BRIDGE_SECRET_HEADER, bridge_secret())
        .json(&serde_json::json!({
            "account": payload.account,
            "nonce": payload.nonce,
            "proof": payload.proof,
        }))
        .send()
        .await;
    match result {
        Ok(response) => {
            // On success, remember the issued ticket so /upload can refuse
            // tickets this dashboard never handed out, before any relay.
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            let value: serde_json::Value = serde_json::from_str(&text)
                .unwrap_or_else(|_| serde_json::json!({ "error": text }));
            if status.is_success() {
                if let Some(ticket) = value.get("ticket").and_then(|v| v.as_str()) {
                    remember_issued_ticket(ticket);
                }
            }
            let status = StatusCode::from_u16(status.as_u16())
                .unwrap_or(StatusCode::BAD_GATEWAY);
            (status, Json(value)).into_response()
        }
        Err(e) => {
            error!("Failed to reach the internal bridge for a verification: {}", e);
            json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable.")
        }
    }
}

async fn handle_upload(mut multipart: Multipart) -> impl IntoResponse {
    let mut account = String::new();
    let mut ticket = String::new();
    let mut mode_raw = String::new();
    let mut bundle_password = String::new();
    let mut file_name: Option<String> = None;
    let mut file_bytes: Option<Vec<u8>> = None;

    loop {
        match multipart.next_field().await {
            Ok(Some(field)) => {
                let name = field.name().unwrap_or("").to_string();
                match name.as_str() {
                    "file" => {
                        file_name = field.file_name().map(|s| s.to_string());
                        match field.bytes().await {
                            Ok(bytes) => file_bytes = Some(bytes.to_vec()),
                            Err(e) => {
                                warn!("Failed to read the uploaded file field: {}", e);
                                return json_error(
                                    StatusCode::BAD_REQUEST,
                                    "Failed to read the uploaded file.",
                                );
                            }
                        }
                    }
                    "account" => account = field.text().await.unwrap_or_default(),
                    "ticket" => ticket = field.text().await.unwrap_or_default(),
                    "mode" => mode_raw = field.text().await.unwrap_or_default(),
                    "bundlePassword" => {
                        bundle_password = field.text().await.unwrap_or_default()
                    }
                    _ => {
                        // Drain and ignore unknown fields.
                        let _ = field.bytes().await;
                    }
                }
            }
            Ok(None) => break,
            Err(e) => {
                warn!("Malformed multipart upload: {}", e);
                return json_error(StatusCode::BAD_REQUEST, "Malformed multipart request.");
            }
        }
    }

    // Cheap local validation first (mirrors the bridge's own checks), in an
    // order that does not burn the upload ticket on a form mistake: the
    // ticket is only spent once the request is otherwise acceptable.
    // Authentication itself already happened at /upload/verify time, inside
    // the server process, before this file was ever sent.
    if account.trim().is_empty() || ticket.is_empty() {
        return json_error(StatusCode::UNAUTHORIZED, "Invalid account or password.");
    }
    let mode: u8 = match mode_raw.trim().parse() {
        Ok(m) if m <= 2 => m,
        _ => {
            return json_error(
                StatusCode::BAD_REQUEST,
                "Unknown library mode (expected 0=Avatar, 1=World, 2=Prop).",
            )
        }
    };
    let file_name = match file_name {
        Some(name) if name.to_lowercase().ends_with(".bee") => name,
        _ => {
            return json_error(
                StatusCode::BAD_REQUEST,
                "Only .bee bundle files are accepted.",
            )
        }
    };
    let file_bytes = match file_bytes {
        Some(bytes) if !bytes.is_empty() => bytes,
        _ => return json_error(StatusCode::BAD_REQUEST, "No file was uploaded."),
    };
    if file_bytes.len() > upload_max_file_bytes() {
        return json_error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "File exceeds the configured size limit.",
        );
    }
    // The ticket must be one this dashboard handed out after a successful
    // verification; a forged or replayed ticket stops here, before the
    // relay, so nothing reaches storage on a failed authentication.
    if !consume_issued_ticket(&ticket) {
        return json_error(StatusCode::UNAUTHORIZED, "Invalid account or password.");
    }

    // Relay the bundle to Zipline and take the URL it returns.
    let zipline_url = zipline_base_url();
    if zipline_url.is_empty() || zipline_token().is_empty() {
        error!("Zipline relay is not configured (ZIPLINE_URL / ZIPLINE_TOKEN).");
        return json_error(StatusCode::BAD_GATEWAY, "File storage upload failed.");
    }
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            error!("Failed to build the relay HTTP client: {}", e);
            return json_error(StatusCode::BAD_GATEWAY, "File storage upload failed.");
        }
    };
    let form = reqwest::multipart::Form::new().part(
        "file",
        reqwest::multipart::Part::bytes(file_bytes).file_name(file_name.clone()),
    );
    let relay_result = client
        .post(format!("{}/api/upload", zipline_url))
        .header(AUTHORIZATION, zipline_token())
        .multipart(form)
        .send()
        .await;
    let stored_url = match relay_result {
        Ok(response) if response.status().is_success() => {
            let text = response.text().await.unwrap_or_default();
            match extract_zipline_url(&text) {
                Some(url) => url,
                None => {
                    error!("Zipline response did not contain an uploaded file URL.");
                    return json_error(StatusCode::BAD_GATEWAY, "File storage upload failed.");
                }
            }
        }
        Ok(response) => {
            error!("Zipline answered with error status: {}", response.status());
            return json_error(StatusCode::BAD_GATEWAY, "File storage upload failed.");
        }
        Err(e) => {
            error!("Failed to relay the file to Zipline: {}", e);
            return json_error(StatusCode::BAD_GATEWAY, "File storage upload failed.");
        }
    };

    // Register the stored URL through the server-internal bridge. The bridge
    // consumes the upload ticket and performs the library write + broadcast.
    info!(
        "Registering uploaded bundle for account '{}' (mode {}, url {})",
        account.trim(),
        mode,
        stored_url
    );
    let add_result = client
        .post(format!("{}/internal/add", bridge_base_url()))
        .header(BRIDGE_SECRET_HEADER, bridge_secret())
        .json(&serde_json::json!({
            "ticket": ticket,
            "account": account,
            "mode": mode,
            "url": stored_url,
            "bundlePassword": bundle_password,
        }))
        .send()
        .await;
    match add_result {
        Ok(response) => passthrough_bridge_response(response).await,
        Err(e) => {
            error!("Failed to reach the internal bridge for registration: {}", e);
            json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable.")
        }
    }
}

/// Zipline's upload response carries the uploaded files under "files";
/// entries are either URL strings or objects with a "url" property
/// depending on the Zipline version, so accept both shapes.
fn extract_zipline_url(response_body: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(response_body).ok()?;
    let first = value.get("files")?.as_array()?.first()?;
    if let Some(url) = first.as_str() {
        return Some(url.to_string());
    }
    first.get("url")?.as_str().map(|s| s.to_string())
}
