use askama::Template;
use axum::{
    routing::get,
    response::{Html, IntoResponse},
    Json,
    Router,
};
use axum::extract::{DefaultBodyLimit, Multipart, Path, Query};
use reqwest::header::AUTHORIZATION;
use tracing_subscriber::EnvFilter;
use tower_http::trace::TraceLayer;
use axum::http::{HeaderMap, Request, StatusCode};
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
    login_title: String,
    login_desc: String,
    login_button: String,
    logout_button: String,
    logged_in_as: String,
    upload_session_expired: String,
    mypage_title: String,
    mypage_desc: String,
    mypage_account_label: String,
    mypage_status_label: String,
    mypage_status_logged_in: String,
    mypage_upload_link: String,
    mypage_upload_desc: String,
    approvals_link: String,
    approvals_desc: String,
    friends_title: String,
    friends_desc: String,
    friends_search_label: String,
    friends_search_placeholder: String,
    friends_search_button: String,
    friends_add_button: String,
    friends_remove_button: String,
    friends_list_label: String,
    friends_empty: String,
    friends_no_results: String,
    approvals_title: String,
    approvals_logged_in: String,
    approvals_pending: String,
    approvals_none: String,
    approvals_code_placeholder: String,
    approvals_approve: String,
    approvals_reject: String,
    approvals_link_title: String,
    approvals_linked: String,
    approvals_unlink: String,
    approvals_unlinked: String,
    approvals_link_id_placeholder: String,
    approvals_link_approve: String,
    approvals_revoke_title: String,
    approvals_sessions_desc: String,
    approvals_sessions_none: String,
    approvals_session_expires: String,
    approvals_revoke: String,
    approvals_permanent_title: String,
    approvals_permanent_desc: String,
    approvals_to_mypage: String,
    approvals_to_upload: String,
    login_authentik: String,
    presence_online: String,
    presence_offline: String,
    presence_unknown: String,
    invite_title: String,
    invite_desc: String,
    invite_world_label: String,
    invite_link_button: String,
    invite_friend_button: String,
    invite_created_label: String,
    invite_copy_button: String,
    invite_copied: String,
    invite_copy_failed: String,
    invite_mine_label: String,
    invite_incoming_label: String,
    invite_mine_empty: String,
    invite_incoming_empty: String,
    invite_revoke_button: String,
    invite_expires_label: String,
    invite_address_label: String,
    invite_target_label: String,
    invite_from_label: String,
    invite_link_only: String,
    invite_error: String,
    invite_page_title: String,
    invite_page_intro: String,
    invite_howto_title: String,
    invite_howto_desc: String,
    invite_invalid_title: String,
    invite_invalid_desc: String,
    invite_unavailable_title: String,
    invite_unavailable_desc: String,
    notifications_title: String,
    notifications_desc: String,
    notifications_unread_label: String,
    notifications_empty: String,
    notifications_read_button: String,
    notifications_read_all_button: String,
    notifications_error: String,
    profile_title: String,
    profile_desc: String,
    profile_display_name_label: String,
    profile_bio_label: String,
    profile_avatar_label: String,
    profile_save_button: String,
    profile_saved: String,
    profile_error: String,
    profile_view_button: String,
    profile_visibility_label: String,
    profile_visibility_public: String,
    profile_visibility_friends: String,
    profile_visibility_private: String,
    profile_share_label: String,
    profile_share_copy_button: String,
    profile_share_copied: String,
    profile_not_visible_title: String,
    profile_not_visible_desc: String,
    profile_login_to_add: String,
    profile_already_friend: String,
    profile_friend_added: String,
    profile_invite_desc: String,
    blocks_title: String,
    blocks_desc: String,
    blocks_empty: String,
    block_button: String,
    unblock_button: String,
    report_button: String,
    report_prompt: String,
    report_done: String,
    moderation_error: String,
    worlds_title: String,
    worlds_desc: String,
    worlds_players_suffix: String,
    worlds_error: String,
    events_title: String,
    events_desc: String,
    events_empty: String,
    events_title_label: String,
    events_description_label: String,
    events_starts_label: String,
    events_create_button: String,
    events_join_button: String,
    events_leave_button: String,
    events_delete_button: String,
    events_attendees_label: String,
    events_created_by_label: String,
    events_error: String,
    events_share_x_button: String,
    perm_title: String,
    perm_desc: String,
    perm_link: String,
    perm_link_desc: String,
    perm_forbidden_title: String,
    perm_forbidden_desc: String,
    perm_your_role: String,
    perm_role_admin: String,
    perm_role_moderator: String,
    perm_role_member: String,
    perm_scope_global: String,
    perm_scope_label: String,
    perm_target_label: String,
    perm_reason_label: String,
    perm_reason_placeholder: String,
    perm_confirm_title: String,
    perm_confirm_button: String,
    perm_cancel_button: String,
    perm_done: String,
    perm_error: String,
    perm_forbidden: String,
    perm_roles_title: String,
    perm_roles_desc: String,
    perm_roles_empty: String,
    perm_roles_group_empty: String,
    perm_roles_member_note: String,
    perm_roles_source_environment: String,
    perm_member_search_placeholder: String,
    perm_member_search_button: String,
    perm_member_search_hint: String,
    perm_member_search_empty: String,
    perm_grant_title: String,
    perm_grant_desc: String,
    perm_grant_button: String,
    perm_reports_title: String,
    perm_reports_desc: String,
    perm_reports_empty: String,
    perm_report_resolve_button: String,
    perm_report_from: String,
    perm_report_target: String,
    perm_suspensions_title: String,
    perm_suspensions_desc: String,
    perm_suspensions_empty: String,
    perm_suspend_button: String,
    perm_suspend_remove_button: String,
    perm_duration_label: String,
    perm_duration_1h: String,
    perm_duration_1d: String,
    perm_duration_7d: String,
    perm_duration_30d: String,
    perm_duration_forever: String,
    perm_audit_title: String,
    perm_audit_desc: String,
    perm_audit_empty: String,
    perm_library_title: String,
    perm_library_desc: String,
    perm_library_empty: String,
    perm_library_hide_button: String,
    perm_library_owner: String,
    perm_library_hidden: String,
    perm_announce_title: String,
    perm_announce_desc: String,
    perm_announce_placeholder: String,
    perm_announce_button: String,
    perm_players_title: String,
    perm_worlds_title: String,
    perm_world_ops_title: String,
    perm_refresh_button: String,
    perm_search_players_placeholder: String,
    perm_clear_worlds_button: String,
    perm_load_world_title: String,
    perm_switch_world_title: String,
    perm_url_label: String,
    perm_password_optional_label: String,
    perm_persistent_label: String,
    perm_strategy_label: String,
    perm_strategy_synchronized: String,
    perm_strategy_immediate: String,
    perm_load_button: String,
    perm_switch_button: String,
    perm_switch_announce_label: String,
    perm_delay_label: String,
    perm_nav_reports: String,
    perm_nav_library: String,
    perm_nav_announce: String,
    perm_nav_suspensions: String,
    perm_nav_roles: String,
    perm_nav_audit: String,
    perm_back_mypage: String,
    perm_account_label: String,
    perm_expires_label: String,
    perm_created_label: String,
    perm_action_label: String,
    perm_actor_label: String,
    perm_confirm_hide: String,
    perm_confirm_remove_suspension: String,
    perm_confirm_clear_worlds: String,
    perm_loading: String,
    perm_library_mine_title: String,
    perm_library_mine_desc: String,
    perm_kick_button: String,
    perm_confirm_kick: String,
    perm_motd_title: String,
    perm_motd_desc: String,
    perm_motd_label: String,
    perm_motd_button: String,
    perm_library_republish_button: String,
    perm_library_delete_button: String,
    perm_confirm_republish: String,
    perm_confirm_delete_library: String,
    perm_nav_events: String,
    perm_nav_motd: String,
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
#[template(path = "permissions.html")]
struct PermissionsTemplate {
    i18n: LocaleDict,
    lang: String,
    account: String,
    csrf_token: String,
    is_admin: bool,
    is_moderator: bool,
    role_label: String,
    invite_worlds: Vec<InviteWorldOption>,
}

#[derive(Template)]
#[template(path = "upload.html")]
struct UploadTemplate {
    i18n: LocaleDict,
    account: String,
    csrf_token: String,
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginTemplate {
    i18n: LocaleDict,
}

#[derive(Deserialize, Debug, Clone)]
struct InviteWorld {
    slug: String,
    name: String,
    address: String,
    #[serde(rename = "apiBase")]
    api_base: String,
    #[serde(rename = "apiKey")]
    api_key: String,
}

#[derive(Debug, Clone)]
struct InviteWorldOption {
    slug: String,
    name: String,
}

#[derive(Template)]
#[template(path = "mypage.html")]
struct MyPageTemplate {
    i18n: LocaleDict,
    account: String,
    csrf_token: String,
    invite_worlds: Vec<InviteWorldOption>,
    show_admin: bool,
}

#[derive(Template)]
#[template(path = "profile.html")]
struct ProfileTemplate {
    i18n: LocaleDict,
    valid: bool,
    account: String,
    display_name: String,
    bio: String,
    avatar_name: String,
    logged_in: bool,
    is_self: bool,
    is_friend: bool,
    csrf_token: String,
    invite_worlds: Vec<InviteWorldOption>,
}

#[derive(Template)]
#[template(path = "invite.html")]
struct InviteTemplate {
    i18n: LocaleDict,
    valid: bool,
    intro: String,
    from_account: String,
    world_name: String,
    address: String,
    target_account: String,
    expires_utc: String,
    error_title: String,
    error_desc: String,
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
    // No CORS layer: every page and API here is same-origin, and the
    // sign-in/upload routes rely on the session cookie, so cross-origin
    // access is not offered at all.
    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "4000".to_string())
        .parse()
        .expect("PORT must be a valid number");

    let app = Router::new()
        .route("/", get(handle_index))
        .route("/api/health", get(handle_health))
        .route("/api/health/json", get(handle_health_json))
        .route("/admin", get(handle_admin_redirect))
        .route("/admin/permissions", get(handle_permissions_page))
        .route("/api/me/roles", get(handle_my_roles))
        .route("/api/admin/roles", get(handle_admin_roles_list))
        .route("/api/admin/roles/set", axum::routing::post(handle_admin_roles_set))
        .route("/api/admin/reports", get(handle_admin_reports_list))
        .route("/api/admin/reports/resolve", axum::routing::post(handle_admin_reports_resolve))
        .route("/api/admin/audit", get(handle_admin_audit_list))
        .route("/api/admin/suspensions", get(handle_admin_suspensions_list))
        .route("/api/admin/suspensions/set", axum::routing::post(handle_admin_suspensions_set))
        .route("/api/admin/suspensions/remove", axum::routing::post(handle_admin_suspensions_remove))
        .route("/api/library/items", get(handle_library_items))
        .route("/api/library/hide", axum::routing::post(handle_library_hide))
        .route(
            "/api/library/republish",
            axum::routing::post(handle_library_republish),
        )
        .route(
            "/api/library/delete",
            axum::routing::post(handle_library_delete),
        )
        .route(
            "/api/admin/players/kick",
            axum::routing::post(handle_admin_players_kick),
        )
        .route(
            "/api/admin/motd",
            get(handle_admin_motd_get).post(handle_admin_motd_set),
        )
        .route("/admin/players", get(handle_get_players))
        .route("/admin/worlds", get(handle_get_worlds))
        .route("/admin/worlds/load", axum::routing::post(handle_post_world_load))
        .route("/admin/worlds/switch", axum::routing::post(handle_switch_world))
        .route("/admin/worlds/clear", axum::routing::delete(handle_clear_worlds))
        .route("/admin/worlds/{net_id}", axum::routing::delete(handle_delete_world))
        .route("/admin/announce", axum::routing::post(handle_announce_all))
        .route("/admin/announce/{uuid}", axum::routing::post(handle_announce_user))
        .route("/login", get(handle_login_page))
        .route("/login/challenge", axum::routing::post(handle_login_challenge))
        .route("/login/verify", axum::routing::post(handle_login_verify))
        .route("/logout", axum::routing::post(handle_logout))
        .route("/mypage", get(handle_mypage_page))
        .route("/u/{account}", get(handle_public_profile_page))
        .route("/api/accounts/search", axum::routing::post(handle_account_search))
        .route("/api/friends", get(handle_friend_list))
        .route("/api/friends/add", axum::routing::post(handle_friend_add))
        .route("/api/friends/remove", axum::routing::post(handle_friend_remove))
        .route("/api/friends/presence", get(handle_friend_presence))
        .route(
            "/api/invites",
            get(handle_invite_list).post(handle_invite_create),
        )
        .route("/api/invites/revoke", axum::routing::post(handle_invite_revoke))
        .route("/invite/{token}", get(handle_invite_page))
        .route("/api/notifications", get(handle_notification_list))
        .route(
            "/api/notifications/read",
            axum::routing::post(handle_notification_read),
        )
        .route(
            "/api/profile",
            get(handle_profile_get).post(handle_profile_update),
        )
        .route("/api/blocks", get(handle_block_list))
        .route("/api/blocks/add", axum::routing::post(handle_block_add))
        .route(
            "/api/blocks/remove",
            axum::routing::post(handle_block_remove),
        )
        .route("/api/reports", axum::routing::post(handle_report_create))
        .route("/api/worlds/list", get(handle_world_list))
        .route(
            "/api/events",
            get(handle_event_list).post(handle_event_create),
        )
        .route("/api/events/delete", axum::routing::post(handle_event_delete))
        .route("/api/events/rsvp", axum::routing::post(handle_event_rsvp))
        .route("/approvals", get(handle_approvals_page))
        .route("/approvals/approve", axum::routing::post(handle_approval_decide))
        .route("/approvals/reject", axum::routing::post(handle_approval_reject))
        .route("/approvals/revoke", axum::routing::post(handle_approval_revoke))
        .route("/link/approve", axum::routing::post(handle_link_approve))
        .route("/link/unlink", axum::routing::post(handle_link_unlink))
        .route("/login/authentik", get(handle_authentik_start))
        .route("/login/authentik/callback", get(handle_authentik_callback))
        .route("/.well-known/jwks.json", get(handle_well_known_jwks))
        .route(
            "/.well-known/basis-equivalence.json",
            get(handle_well_known_metadata),
        )
        .route("/upload", get(handle_upload_page))
        .route("/upload/challenge", axum::routing::post(handle_upload_challenge))
        .route("/upload/verify", axum::routing::post(handle_upload_verify))
        .route(
            "/upload",
            axum::routing::post(handle_upload)
                .layer(DefaultBodyLimit::max(upload_max_file_bytes() + 256 * 1024)),
        )
        .layer(
            TraceLayer::new_for_http().make_span_with(|request: &Request<axum::body::Body>| {
                tracing::info_span!(
                    "http",
                    method = %request.method(),
                    uri = %masked_uri(request.uri().path_and_query().map(|v| v.as_str()).unwrap_or("/")),
                    version = ?request.version()
                )
            }),
        );

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    info!("🚀 Dashboard Server running on http://{}", addr);

    axum::serve(listener, app).await.unwrap();
}


fn masked_uri(path_and_query: &str) -> String {
    let path = path_and_query.split('?').next().unwrap_or("/");
    if let Some(rest) = path.strip_prefix("/invite/") {
        if !rest.is_empty() {
            return "/invite/<redacted>".to_string();
        }
    }
    path.to_string()
}

fn get_locale(headers: &HeaderMap) -> LocaleDict {
    let accept_lang = headers
        .get("accept-language")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let japanese = accept_lang
        .split(',')
        .filter_map(|part| {
            let tag = part.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
            if tag == "ja" || tag.starts_with("ja-") {
                Some(true)
            } else if tag == "en" || tag.starts_with("en-") {
                Some(false)
            } else {
                None
            }
        })
        .next()
        .unwrap_or(false);
    let toml_str = if japanese {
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

fn role_rank(role: &str) -> u8 {
    match role.trim().to_ascii_lowercase().as_str() {
        "admin" => 3,
        "moderator" => 2,
        "member" => 1,
        _ => 0,
    }
}

#[derive(Debug, Clone, Default)]
struct ActorRoles {
    global: String,
    worlds: std::collections::HashMap<String, String>,
}

impl ActorRoles {
    fn max_rank(&self) -> u8 {
        let mut rank = role_rank(&self.global);
        for role in self.worlds.values() {
            rank = rank.max(role_rank(role));
        }
        rank
    }

    fn is_moderator_or_above(&self) -> bool {
        self.max_rank() >= 2
    }

    fn is_admin(&self) -> bool {
        self.max_rank() >= 3
    }

    fn label_key(&self) -> &'static str {
        match self.max_rank() {
            3 => "admin",
            2 => "moderator",
            _ => "member",
        }
    }
}

fn parse_actor_roles(value: &serde_json::Value) -> ActorRoles {
    let global = value
        .get("global")
        .and_then(|v| v.as_str())
        .unwrap_or("member")
        .to_string();
    let mut worlds = std::collections::HashMap::new();
    if let Some(map) = value.get("worlds").and_then(|v| v.as_object()) {
        for (slug, role) in map {
            if let Some(role) = role.as_str() {
                worlds.insert(slug.clone(), role.to_string());
            }
        }
    }
    ActorRoles { global, worlds }
}

async fn fetch_actor_roles(account: &str) -> Result<ActorRoles, axum::response::Response> {
    match bridge_post(
        "/internal/roles/get",
        serde_json::json!({ "account": account }),
    )
    .await
    {
        Ok((status, value)) if status.is_success() => Ok(parse_actor_roles(&value)),
        Ok((status, value)) => Err((status, Json(value)).into_response()),
        Err(_) => Err(json_error(
            StatusCode::BAD_GATEWAY,
            "Internal bridge is unreachable.",
        )),
    }
}

fn forbidden_response() -> axum::response::Response {
    (
        StatusCode::FORBIDDEN,
        Json(serde_json::json!({
            "error": "Insufficient permission.",
            "code": "forbidden",
        })),
    )
        .into_response()
}

async fn require_role(
    headers: &HeaderMap,
    min_rank: u8,
) -> Result<(String, String, ActorRoles), axum::response::Response> {
    let (session_token, account, _amr) = match require_session(headers).await {
        Some(v) => v,
        None => {
            return Err(json_error(
                StatusCode::UNAUTHORIZED,
                "Sign in required.",
            ))
        }
    };
    let roles = fetch_actor_roles(&account).await?;
    if roles.max_rank() < min_rank {
        return Err(forbidden_response());
    }
    Ok((session_token, account, roles))
}

fn check_csrf_header(
    headers: &HeaderMap,
    session_token: &str,
) -> Result<(), axum::response::Response> {
    let supplied = headers
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    check_csrf_and_origin(headers, session_token, supplied)
}

fn valid_scope(scope: &str) -> bool {
    let scope = scope.trim();
    scope == "*"
        || (!scope.is_empty()
            && scope.chars().count() <= 64
            && scope
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')))
}

fn valid_target(target: &str) -> bool {
    let target = target.trim();
    !target.is_empty() && target.chars().count() <= 128
}

fn valid_reason(reason: &str) -> bool {
    let reason = reason.trim();
    !reason.is_empty() && reason.chars().count() <= 1000
}

fn valid_uuid(uuid: &str) -> bool {
    let uuid = uuid.trim();
    !uuid.is_empty()
        && uuid.chars().count() <= 256
        && !uuid.chars().any(|c| c.is_control())
}

fn valid_motd(motd: &str) -> bool {
    motd.chars().count() <= 256
        && !motd.chars().any(|c| c.is_control() && c != '\n')
}

fn valid_suspension_hours(hours: Option<i64>) -> bool {
    matches!(hours, None | Some(1) | Some(24) | Some(168) | Some(720))
}

async fn handle_admin_redirect() -> impl IntoResponse {
    axum::response::Redirect::permanent("/admin/permissions")
}

fn forbidden_page(headers: &HeaderMap) -> axum::response::Response {
    let i18n = get_locale(headers);
    let lang = if i18n.perm_title == "サーバーアクション" {
        "ja"
    } else {
        "en"
    };
    let html = format!(
        "<!DOCTYPE html><html lang=\"{lang}\"><head><meta charset=\"UTF-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{title}</title><style>body{{font-family:system-ui,sans-serif;margin:0;padding:24px;background:#f3f6fb;color:#172033}}\
         main{{max-width:640px;margin:auto;background:#fff;border:1px solid #dbe3ef;border-radius:12px;padding:20px}}\
         p{{color:#64748b;overflow-wrap:anywhere}}</style></head><body><main>\
         <h1>{title}</h1><p>{desc}</p><p><a href=\"/mypage\">{back}</a></p></main></body></html>",
        lang = lang,
        title = html_escape(&i18n.perm_forbidden_title),
        desc = html_escape(&i18n.perm_forbidden_desc),
        back = html_escape(&i18n.perm_back_mypage),
    );
    (StatusCode::FORBIDDEN, Html(html)).into_response()
}

async fn handle_permissions_page(headers: HeaderMap) -> impl IntoResponse {
    let (session_token, account, roles) = match require_role(&headers, 1).await {
        Ok(v) => v,
        Err(resp) if resp.status() == StatusCode::UNAUTHORIZED => {
            return axum::response::Redirect::to("/login").into_response()
        }
        Err(resp) if resp.status() == StatusCode::FORBIDDEN => {
            return forbidden_page(&headers)
        }
        Err(resp) => return resp,
    };
    let i18n = get_locale(&headers);
    let lang = if i18n.perm_title == "サーバーアクション" {
        "ja".to_string()
    } else {
        "en".to_string()
    };
    let role_label = match roles.label_key() {
        "admin" => i18n.perm_role_admin.clone(),
        "moderator" => i18n.perm_role_moderator.clone(),
        _ => i18n.perm_role_member.clone(),
    };
    let invite_worlds = invite_worlds()
        .iter()
        .map(|world| InviteWorldOption {
            slug: world.slug.clone(),
            name: world.name.clone(),
        })
        .collect();
    Html(
        PermissionsTemplate {
            i18n,
            lang,
            account,
            csrf_token: csrf_token_for_session(&session_token),
            is_admin: roles.is_admin(),
            is_moderator: roles.is_moderator_or_above(),
            role_label,
            invite_worlds,
        }
        .render()
        .unwrap(),
    )
    .into_response()
}

async fn handle_my_roles(headers: HeaderMap) -> impl IntoResponse {
    let (_session_token, account, _amr) = match require_session(&headers).await {
        Some(v) => v,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in required."),
    };
    match bridge_post(
        "/internal/roles/get",
        serde_json::json!({ "account": account }),
    )
    .await
    {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

async fn admin_bridge_list(
    headers: &HeaderMap,
    bridge_path: &str,
) -> axum::response::Response {
    let (_session_token, account, _roles) = match require_role(headers, 2).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    bridge_passthrough(bridge_path, serde_json::json!({ "actor": account })).await
}

async fn handle_admin_roles_list(headers: HeaderMap) -> impl IntoResponse {
    admin_bridge_list(&headers, "/internal/roles/list").await
}

async fn handle_admin_reports_list(headers: HeaderMap) -> impl IntoResponse {
    admin_bridge_list(&headers, "/internal/reports/list").await
}

async fn handle_admin_audit_list(headers: HeaderMap) -> impl IntoResponse {
    admin_bridge_list(&headers, "/internal/audit/list").await
}

async fn handle_admin_suspensions_list(headers: HeaderMap) -> impl IntoResponse {
    admin_bridge_list(&headers, "/internal/suspensions/list").await
}

#[derive(Deserialize)]
struct RoleSetPayload {
    target: String,
    scope: String,
    role: String,
    reason: String,
    csrf: String,
}

async fn handle_admin_roles_set(
    headers: HeaderMap,
    Json(payload): Json<RoleSetPayload>,
) -> impl IntoResponse {
    let (session_token, account, _roles) = match require_role(&headers, 3).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let target = payload.target.trim().to_string();
    let scope = payload.scope.trim().to_string();
    let role = payload.role.trim().to_ascii_lowercase();
    let reason = payload.reason.trim().to_string();
    if !valid_target(&target)
        || !valid_scope(&scope)
        || !matches!(role.as_str(), "admin" | "moderator" | "member")
        || !valid_reason(&reason)
    {
        return json_error(StatusCode::BAD_REQUEST, "Invalid role change.");
    }
    bridge_passthrough(
        "/internal/roles/set",
        serde_json::json!({
            "actor": account,
            "target": target,
            "scope": scope,
            "role": role,
            "reason": reason,
        }),
    )
    .await
}

#[derive(Deserialize)]
struct ReportResolvePayload {
    id: serde_json::Value,
    reason: String,
    csrf: String,
}

async fn handle_admin_reports_resolve(
    headers: HeaderMap,
    Json(payload): Json<ReportResolvePayload>,
) -> impl IntoResponse {
    let (session_token, account, _roles) = match require_role(&headers, 2).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let reason = payload.reason.trim().to_string();
    if !valid_reason(&reason) {
        return json_error(StatusCode::BAD_REQUEST, "Reason is required.");
    }
    bridge_passthrough(
        "/internal/reports/resolve",
        serde_json::json!({
            "actor": account,
            "id": payload.id,
            "reason": reason,
        }),
    )
    .await
}

#[derive(Deserialize)]
struct SuspensionSetPayload {
    target: String,
    scope: String,
    hours: Option<i64>,
    reason: String,
    csrf: String,
}

async fn handle_admin_suspensions_set(
    headers: HeaderMap,
    Json(payload): Json<SuspensionSetPayload>,
) -> impl IntoResponse {
    let (session_token, account, _roles) = match require_role(&headers, 2).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let target = payload.target.trim().to_string();
    let scope = payload.scope.trim().to_string();
    let reason = payload.reason.trim().to_string();
    if !valid_target(&target)
        || !valid_scope(&scope)
        || !valid_suspension_hours(payload.hours)
        || !valid_reason(&reason)
    {
        return json_error(StatusCode::BAD_REQUEST, "Invalid suspension.");
    }
    bridge_passthrough(
        "/internal/suspensions/set",
        serde_json::json!({
            "actor": account,
            "target": target,
            "scope": scope,
            "hours": payload.hours,
            "reason": reason,
        }),
    )
    .await
}

#[derive(Deserialize)]
struct SuspensionRemovePayload {
    target: String,
    scope: String,
    reason: String,
    csrf: String,
}

async fn handle_admin_suspensions_remove(
    headers: HeaderMap,
    Json(payload): Json<SuspensionRemovePayload>,
) -> impl IntoResponse {
    let (session_token, account, _roles) = match require_role(&headers, 2).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let target = payload.target.trim().to_string();
    let scope = payload.scope.trim().to_string();
    let reason = payload.reason.trim().to_string();
    if !valid_target(&target) || !valid_scope(&scope) || !valid_reason(&reason) {
        return json_error(StatusCode::BAD_REQUEST, "Invalid suspension removal.");
    }
    bridge_passthrough(
        "/internal/suspensions/remove",
        serde_json::json!({
            "actor": account,
            "target": target,
            "scope": scope,
            "reason": reason,
        }),
    )
    .await
}

async fn handle_library_items(headers: HeaderMap) -> impl IntoResponse {
    let (_session_token, account, _amr) = match require_session(&headers).await {
        Some(v) => v,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in required."),
    };
    bridge_passthrough(
        "/internal/library/list",
        serde_json::json!({ "actor": account }),
    )
    .await
}

#[derive(Deserialize)]
struct LibraryActionPayload {
    id: serde_json::Value,
    reason: String,
    csrf: String,
}

async fn library_action(
    headers: &HeaderMap,
    payload: LibraryActionPayload,
    bridge_path: &str,
) -> axum::response::Response {
    let (session_token, account, _amr) = match require_session(headers).await {
        Some(v) => v,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in required."),
    };
    if let Err(resp) = check_csrf_and_origin(headers, &session_token, &payload.csrf) {
        return resp;
    }
    let reason = payload.reason.trim().to_string();
    if !valid_reason(&reason) {
        return json_error(StatusCode::BAD_REQUEST, "Reason is required.");
    }
    bridge_passthrough(
        bridge_path,
        serde_json::json!({
            "actor": account,
            "id": payload.id,
            "reason": reason,
        }),
    )
    .await
}

async fn handle_library_hide(
    headers: HeaderMap,
    Json(payload): Json<LibraryActionPayload>,
) -> impl IntoResponse {
    library_action(&headers, payload, "/internal/library/hide").await
}

async fn handle_library_republish(
    headers: HeaderMap,
    Json(payload): Json<LibraryActionPayload>,
) -> impl IntoResponse {
    library_action(&headers, payload, "/internal/library/republish").await
}

async fn handle_library_delete(
    headers: HeaderMap,
    Json(payload): Json<LibraryActionPayload>,
) -> impl IntoResponse {
    library_action(&headers, payload, "/internal/library/delete").await
}

#[derive(Deserialize)]
struct PlayerKickPayload {
    uuid: String,
    reason: String,
    csrf: String,
}

async fn handle_admin_players_kick(
    headers: HeaderMap,
    Json(payload): Json<PlayerKickPayload>,
) -> impl IntoResponse {
    let (session_token, account, _roles) = match require_role(&headers, 2).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let uuid = payload.uuid.trim().to_string();
    let reason = payload.reason.trim().to_string();
    if !valid_uuid(&uuid) || !valid_reason(&reason) {
        return json_error(StatusCode::BAD_REQUEST, "Invalid kick.");
    }
    bridge_passthrough(
        "/internal/players/kick",
        serde_json::json!({
            "actor": account,
            "uuid": uuid,
            "reason": reason,
        }),
    )
    .await
}

async fn handle_admin_motd_get(headers: HeaderMap) -> impl IntoResponse {
    let (_session_token, account, _roles) = match require_role(&headers, 3).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    bridge_passthrough(
        "/internal/motd/get",
        serde_json::json!({ "actor": account }),
    )
    .await
}

#[derive(Deserialize)]
struct MotdSetPayload {
    motd: String,
    reason: String,
    csrf: String,
}

async fn handle_admin_motd_set(
    headers: HeaderMap,
    Json(payload): Json<MotdSetPayload>,
) -> impl IntoResponse {
    let (session_token, account, _roles) = match require_role(&headers, 3).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let reason = payload.reason.trim().to_string();
    if !valid_motd(&payload.motd) || !valid_reason(&reason) {
        return json_error(StatusCode::BAD_REQUEST, "Invalid MOTD.");
    }
    bridge_passthrough(
        "/internal/motd/set",
        serde_json::json!({
            "actor": account,
            "motd": payload.motd,
            "reason": reason,
        }),
    )
    .await
}


async fn handle_get_players(headers: HeaderMap) -> impl IntoResponse {
    let (_session_token, _account, _roles) = match require_role(&headers, 2).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };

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
    let (_session_token, _account, _roles) = match require_role(&headers, 2).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };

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

async fn handle_post_world_load(headers: HeaderMap, Json(payload): Json<LoadWorldPayload>) -> impl IntoResponse {
    let (session_token, _account, _roles) = match require_role(&headers, 3).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_header(&headers, &session_token) {
        return resp;
    }

    info!("Triggering world load for URL: {}", payload.url);
    match send_api_request(reqwest::Method::POST, "/api/worlds", Some(payload)).await {
        Ok(res) if res.status().is_success() => StatusCode::OK.into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn handle_delete_world(headers: HeaderMap, Path(net_id): Path<String>) -> impl IntoResponse {
    let (session_token, _account, _roles) = match require_role(&headers, 3).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_header(&headers, &session_token) {
        return resp;
    }

    info!("Triggering world unload for ID: {}", net_id);
    match send_api_request::<()>(reqwest::Method::DELETE, &format!("/api/worlds/{}", net_id), None).await {
        Ok(res) if res.status().is_success() => StatusCode::OK.into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn handle_clear_worlds(headers: HeaderMap) -> impl IntoResponse {
    let (session_token, _account, _roles) = match require_role(&headers, 3).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_header(&headers, &session_token) {
        return resp;
    }

    info!("Triggering clear-all worlds command");
    match send_api_request::<()>(reqwest::Method::DELETE, "/api/worlds", None).await {
        Ok(res) if res.status().is_success() => StatusCode::OK.into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn handle_switch_world(headers: HeaderMap, Json(payload): Json<SwitchWorldPayload>) -> impl IntoResponse {
    let (session_token, _account, _roles) = match require_role(&headers, 3).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_header(&headers, &session_token) {
        return resp;
    }

    info!("Triggering world switch sync to URL: {} with delay: {}s", payload.url, payload.delay);
    match send_api_request(reqwest::Method::POST, "/api/worlds/switch", Some(payload)).await {
        Ok(res) if res.status().is_success() => StatusCode::OK.into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn handle_announce_all(headers: HeaderMap, Json(payload): Json<AnnouncePayload>) -> impl IntoResponse {
    let (session_token, _account, _roles) = match require_role(&headers, 2).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_header(&headers, &session_token) {
        return resp;
    }

    info!("Broadcasting global announcement: {}", payload.message);
    match send_api_request(reqwest::Method::POST, "/api/announce", Some(payload)).await {
        Ok(res) if res.status().is_success() => StatusCode::OK.into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn handle_announce_user(headers: HeaderMap, Path(uuid): Path<String>, Json(payload): Json<AnnouncePayload>) -> impl IntoResponse {
    let (session_token, _account, _roles) = match require_role(&headers, 2).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_header(&headers, &session_token) {
        return resp;
    }

    info!("Sending targeted announcement to user [{}]: {}", uuid, payload.message);
    match send_api_request(reqwest::Method::POST, &format!("/api/announce/{}", uuid), Some(payload)).await {
        Ok(res) if res.status().is_success() => StatusCode::OK.into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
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
//   SESSION_COOKIE_SECURE  set the Secure attribute on the session cookie
//                      (default true; set false only for plain-http local
//                      testing)
//
// Sign-in and uploading are separate pages: /login verifies the proof once
// and the bridge issues a reusable session token (default 12 hours, see
// ACCOUNTSERV_WEB_SESSION_TTL_* on the bridge), which this dashboard keeps
// in an HttpOnly cookie — script never sees it. /upload requires that
// cookie plus a per-session CSRF token and a same-origin Origin header;
// each upload mints a fresh single-use ticket against the session inside
// the bridge, so the bridge secret alone still cannot create a ticket for
// any account. The legacy single-form flow (/upload/challenge,
// /upload/verify, ticket in the upload form) is kept working unchanged.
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


const SESSION_COOKIE_NAME: &str = "basis_session";

/// CSRF tokens bound to live sessions, keyed by the session token. The
/// bridge remains the authority on session validity; this map only ties a
/// page-rendered token to the cookie that must present it back.
static SESSION_CSRF: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<String, (String, std::time::Instant)>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));

fn random_hex_token() -> String {
    use std::io::Read;
    let mut bytes = [0u8; 32];
    if let Ok(mut file) = std::fs::File::open("/dev/urandom") {
        let _ = file.read_exact(&mut bytes);
    }
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn csrf_token_for_session(session_token: &str) -> String {
    if let Ok(mut map) = SESSION_CSRF.lock() {
        let now = std::time::Instant::now();
        map.retain(|_, (_, issued)| now.duration_since(*issued).as_secs() < 24 * 60 * 60);
        if let Some((token, _)) = map.get(session_token) {
            return token.clone();
        }
        let token = random_hex_token();
        map.insert(session_token.to_string(), (token.clone(), now));
        return token;
    }
    String::new()
}

fn csrf_matches(session_token: &str, supplied: &str) -> bool {
    if supplied.is_empty() {
        return false;
    }
    if let Ok(map) = SESSION_CSRF.lock() {
        if let Some((token, _)) = map.get(session_token) {
            // Lengths are fixed (hex), so a plain compare leaks nothing
            // useful; still fold the whole string to avoid early exit.
            let mut diff = token.len() ^ supplied.len();
            for (a, b) in token.bytes().zip(supplied.bytes()) {
                diff |= (a ^ b) as usize;
            }
            return diff == 0;
        }
    }
    false
}

fn session_cookie_value(headers: &HeaderMap) -> Option<String> {
    let cookie = headers.get("cookie")?.to_str().ok()?;
    for part in cookie.split(';') {
        let part = part.trim();
        if let Some(value) = part.strip_prefix(&format!("{}=", SESSION_COOKIE_NAME)) {
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

fn session_cookie_header(session_token: &str, max_age_seconds: i64) -> String {
    let secure = if env::var("SESSION_COOKIE_SECURE")
        .map(|v| v.eq_ignore_ascii_case("false") || v == "0")
        .unwrap_or(false)
    {
        ""
    } else {
        "; Secure"
    };
    format!(
        "{}={}; HttpOnly{}; SameSite=Lax; Path=/; Max-Age={}",
        SESSION_COOKIE_NAME, session_token, secure, max_age_seconds
    )
}

/// Same-origin check for state-changing requests: when the browser sends an
/// Origin header its host must match the Host header. Requests without an
/// Origin (non-browser clients) still need the CSRF token / proof, so this
/// is one layer, not the only one.
fn origin_ok(headers: &HeaderMap) -> bool {
    let origin = match headers.get("origin").and_then(|v| v.to_str().ok()) {
        Some(o) => o,
        None => return true,
    };
    let host = match headers.get("host").and_then(|v| v.to_str().ok()) {
        Some(h) => h,
        None => return false,
    };
    let origin_host = origin
        .split("://")
        .nth(1)
        .unwrap_or(origin)
        .split('/')
        .next()
        .unwrap_or("");
    origin_host.eq_ignore_ascii_case(host)
}

async fn bridge_post(path: &str, body: serde_json::Value) -> Result<(StatusCode, serde_json::Value), String> {
    let client = reqwest::Client::new();
    let response = client
        .post(format!("{}{}", bridge_base_url(), path))
        .header(BRIDGE_SECRET_HEADER, bridge_secret())
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = StatusCode::from_u16(response.status().as_u16())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    let text = response.text().await.unwrap_or_default();
    let value: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|_| serde_json::json!({ "error": text }));
    Ok((status, value))
}

#[derive(Deserialize)]
struct LoginPageQuery {
    next: Option<String>,
}

fn safe_next_path(next: Option<&str>) -> Option<String> {
    let next = next?;
    let account = next.strip_prefix("/u/")?;
    if !account.is_empty()
        && account
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    {
        Some(next.to_string())
    } else {
        None
    }
}

async fn handle_login_page(
    headers: HeaderMap,
    Query(query): Query<LoginPageQuery>,
) -> impl IntoResponse {
    // Already signed in? Go straight to the upload page.
    if let Some(session_token) = session_cookie_value(&headers) {
        if let Ok((status, _)) = bridge_post(
            "/internal/session/whoami",
            serde_json::json!({ "sessionToken": session_token }),
        )
        .await
        {
            if status.is_success() {
                let target = safe_next_path(query.next.as_deref())
                    .unwrap_or_else(|| "/mypage".to_string());
                return axum::response::Redirect::to(&target).into_response();
            }
        }
    }
    let i18n = get_locale(&headers);
    Html(LoginTemplate { i18n }.render().unwrap()).into_response()
}

async fn handle_login_challenge(
    headers: HeaderMap,
    Json(payload): Json<UploadChallengePayload>,
) -> impl IntoResponse {
    if !origin_ok(&headers) {
        return json_error(StatusCode::FORBIDDEN, "Cross-origin request refused.");
    }
    match bridge_post(
        "/internal/challenge",
        serde_json::json!({ "account": payload.account }),
    )
    .await
    {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(e) => {
            error!("Failed to reach the internal bridge for a challenge: {}", e);
            json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable.")
        }
    }
}

async fn handle_login_verify(
    headers: HeaderMap,
    Json(payload): Json<UploadVerifyPayload>,
) -> impl IntoResponse {
    if !origin_ok(&headers) {
        return json_error(StatusCode::FORBIDDEN, "Cross-origin request refused.");
    }
    // The bridge verifies the proof and, only then, issues the session. The
    // session token goes into an HttpOnly cookie and is never returned to
    // script; a fresh one is minted on every sign-in (no fixation).
    match bridge_post(
        "/internal/verify",
        serde_json::json!({
            "account": payload.account,
            "nonce": payload.nonce,
            "proof": payload.proof,
            "session": true,
        }),
    )
    .await
    {
        Ok((status, value)) if status.is_success() => {
            let session_token = value
                .get("sessionToken")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let max_age = value
                .get("sessionExpiresInSeconds")
                .and_then(|v| v.as_i64())
                .unwrap_or(12 * 60 * 60);
            let account = value
                .get("account")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if session_token.is_empty() {
                return json_error(StatusCode::BAD_GATEWAY, "Internal bridge did not issue a session.");
            }
            // Bind a fresh CSRF token to this session.
            if let Ok(mut map) = SESSION_CSRF.lock() {
                map.insert(
                    session_token.clone(),
                    (random_hex_token(), std::time::Instant::now()),
                );
            }
            let mut response = Json(serde_json::json!({ "ok": true, "account": account }))
                .into_response();
            if let Ok(cookie) = session_cookie_header(&session_token, max_age).parse() {
                response.headers_mut().insert(axum::http::header::SET_COOKIE, cookie);
            }
            response
        }
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(e) => {
            error!("Failed to reach the internal bridge for a verification: {}", e);
            json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable.")
        }
    }
}

async fn handle_logout(headers: HeaderMap) -> impl IntoResponse {
    if !origin_ok(&headers) {
        return json_error(StatusCode::FORBIDDEN, "Cross-origin request refused.");
    }
    if let Some(session_token) = session_cookie_value(&headers) {
        let supplied_csrf = headers
            .get("x-csrf-token")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !csrf_matches(&session_token, supplied_csrf) {
            return json_error(StatusCode::FORBIDDEN, "Invalid CSRF token.");
        }
        let _ = bridge_post(
            "/internal/session/logout",
            serde_json::json!({ "sessionToken": session_token }),
        )
        .await;
        if let Ok(mut map) = SESSION_CSRF.lock() {
            map.remove(&session_token);
        }
    }
    let mut response = Json(serde_json::json!({ "ok": true })).into_response();
    if let Ok(cookie) = session_cookie_header("", 0).parse() {
        response.headers_mut().insert(axum::http::header::SET_COOKIE, cookie);
    }
    response
}

async fn handle_mypage_page(headers: HeaderMap) -> impl IntoResponse {
    let session_token = match session_cookie_value(&headers) {
        Some(token) => token,
        None => return axum::response::Redirect::to("/login").into_response(),
    };
    match bridge_post(
        "/internal/session/whoami",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
    {
        Ok((status, value)) if status.is_success() => {
            let account = value
                .get("account")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let csrf_token = csrf_token_for_session(&session_token);
            let i18n = get_locale(&headers);
            let invite_worlds = invite_worlds()
                .iter()
                .map(|world| InviteWorldOption {
                    slug: world.slug.clone(),
                    name: world.name.clone(),
                })
                .collect();
            let show_admin = true;
            Html(
                MyPageTemplate {
                    i18n,
                    account,
                    csrf_token,
                    invite_worlds,
                    show_admin,
                }
                .render()
                .unwrap(),
            )
            .into_response()
        }
        _ => axum::response::Redirect::to("/login").into_response(),
    }
}

#[derive(Deserialize)]
struct AccountSearchPayload {
    query: String,
    csrf: String,
}

#[derive(Deserialize)]
struct FriendChangePayload {
    account: String,
    csrf: String,
}

async fn handle_account_search(
    headers: HeaderMap,
    Json(payload): Json<AccountSearchPayload>,
) -> impl IntoResponse {
    if !origin_ok(&headers) {
        return json_error(StatusCode::FORBIDDEN, "Cross-origin request refused.");
    }
    let session_token = match session_cookie_value(&headers) {
        Some(token) => token,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in required."),
    };
    if !csrf_matches(&session_token, &payload.csrf) {
        return json_error(StatusCode::FORBIDDEN, "Invalid CSRF token.");
    }
    if payload.query.trim().chars().count() < 2 {
        return (StatusCode::OK, Json(serde_json::json!({ "accounts": [] }))).into_response();
    }
    match bridge_post(
        "/internal/accounts/search",
        serde_json::json!({ "sessionToken": session_token, "query": payload.query }),
    )
    .await
    {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

async fn handle_friend_list(headers: HeaderMap) -> impl IntoResponse {
    let session_token = match session_cookie_value(&headers) {
        Some(token) => token,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in required."),
    };
    match bridge_post(
        "/internal/friends/list",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
    {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

async fn friend_change(
    headers: HeaderMap,
    payload: FriendChangePayload,
    bridge_path: &str,
) -> axum::response::Response {
    if !origin_ok(&headers) {
        return json_error(StatusCode::FORBIDDEN, "Cross-origin request refused.");
    }
    let session_token = match session_cookie_value(&headers) {
        Some(token) => token,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in required."),
    };
    if !csrf_matches(&session_token, &payload.csrf) {
        return json_error(StatusCode::FORBIDDEN, "Invalid CSRF token.");
    }
    match bridge_post(
        bridge_path,
        serde_json::json!({ "sessionToken": session_token, "account": payload.account }),
    )
    .await
    {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

async fn handle_friend_add(
    headers: HeaderMap,
    Json(payload): Json<FriendChangePayload>,
) -> impl IntoResponse {
    friend_change(headers, payload, "/internal/friends/add").await
}

async fn handle_friend_remove(
    headers: HeaderMap,
    Json(payload): Json<FriendChangePayload>,
) -> impl IntoResponse {
    friend_change(headers, payload, "/internal/friends/remove").await
}

fn parse_invite_worlds(raw: Option<&str>) -> Vec<InviteWorld> {
    let raw = match raw {
        Some(value) if !value.trim().is_empty() => value,
        _ => return Vec::new(),
    };
    match serde_json::from_str::<Vec<InviteWorld>>(raw) {
        Ok(worlds) => worlds
            .into_iter()
            .filter(|world| {
                !world.slug.trim().is_empty()
                    && !world.name.trim().is_empty()
                    && !world.address.trim().is_empty()
                    && !world.api_base.trim().is_empty()
                    && !world.api_key.is_empty()
            })
            .collect(),
        Err(_) => {
            warn!("INVITE_WORLDS is not a valid JSON array; invites are disabled.");
            Vec::new()
        }
    }
}

fn invite_worlds() -> Vec<InviteWorld> {
    parse_invite_worlds(env::var("INVITE_WORLDS").ok().as_deref())
}

async fn fetch_world_player_uuids(
    world: InviteWorld,
) -> Result<std::collections::HashSet<String>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .get(format!(
            "{}/api/players",
            world.api_base.trim().trim_end_matches('/')
        ))
        .header(AUTHORIZATION, format!("Bearer {}", world.api_key))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("status {}", response.status()));
    }
    let value: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    let players = value
        .get("players")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "players missing".to_string())?;
    Ok(players
        .iter()
        .filter_map(|player| player.get("uuid").and_then(|v| v.as_str()))
        .map(|uuid| uuid.to_ascii_lowercase())
        .collect())
}

fn presence_friends_json(
    targets: &[(String, String)],
    online: &std::collections::HashMap<String, (String, String)>,
    any_world_failed: bool,
) -> serde_json::Value {
    let friends: Vec<serde_json::Value> = targets
        .iter()
        .map(|(account, uuid)| match online.get(&uuid.to_ascii_lowercase()) {
            Some((slug, name)) => serde_json::json!({
                "account": account,
                "online": true,
                "unknown": false,
                "worldSlug": slug,
                "worldName": name,
            }),
            None => serde_json::json!({
                "account": account,
                "online": false,
                "unknown": any_world_failed,
                "worldSlug": null,
                "worldName": null,
            }),
        })
        .collect();
    serde_json::json!({ "friends": friends })
}

async fn handle_friend_presence(headers: HeaderMap) -> impl IntoResponse {
    let session_token = match session_cookie_value(&headers) {
        Some(token) => token,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in required."),
    };
    let worlds = invite_worlds();
    if worlds.is_empty() {
        return json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Invites are not configured.",
        );
    }
    let (status, value) = match bridge_post(
        "/internal/friends/presence-targets",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
    {
        Ok(result) => result,
        Err(_) => {
            return json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable.")
        }
    };
    if !status.is_success() {
        return (status, Json(value)).into_response();
    }
    let targets: Vec<(String, String)> = match value.get("friends").and_then(|v| v.as_array()) {
        Some(friends) => friends
            .iter()
            .filter_map(|friend| {
                let account = friend.get("account").and_then(|v| v.as_str())?;
                let uuid = friend.get("uuid").and_then(|v| v.as_str())?;
                Some((account.to_string(), uuid.to_string()))
            })
            .collect(),
        None => {
            return json_error(
                StatusCode::BAD_GATEWAY,
                "Internal bridge returned an invalid response.",
            )
        }
    };
    let mut tasks = tokio::task::JoinSet::new();
    for world in worlds {
        let slug = world.slug.clone();
        let name = world.name.clone();
        tasks.spawn(async move {
            let result = fetch_world_player_uuids(world).await;
            (slug, name, result)
        });
    }
    let mut online: std::collections::HashMap<String, (String, String)> =
        std::collections::HashMap::new();
    let mut any_world_failed = false;
    while let Some(joined) = tasks.join_next().await {
        match joined {
            Ok((slug, name, Ok(uuids))) => {
                for uuid in uuids {
                    online.entry(uuid).or_insert_with(|| (slug.clone(), name.clone()));
                }
            }
            Ok((slug, _, Err(e))) => {
                any_world_failed = true;
                warn!("Failed to fetch players for world {}: {}", slug, e);
            }
            Err(e) => {
                any_world_failed = true;
                warn!("Player fetch task failed: {}", e);
            }
        }
    }
    (
        StatusCode::OK,
        Json(presence_friends_json(&targets, &online, any_world_failed)),
    )
        .into_response()
}

fn build_invite_url(
    public_url: Option<&str>,
    host: Option<&str>,
    forwarded_proto: Option<&str>,
    token: &str,
) -> String {
    let path = format!("/invite/{}", urlencoding(token));
    if let Some(base) = public_url.map(|v| v.trim().trim_end_matches('/')) {
        if !base.is_empty() {
            return format!("{}{}", base, path);
        }
    }
    let host = host.unwrap_or("localhost").trim();
    let host = if host.is_empty() { "localhost" } else { host };
    let scheme = match forwarded_proto
        .and_then(|v| v.split(',').next())
        .map(|v| v.trim().to_ascii_lowercase())
        .as_deref()
    {
        Some("http") => "http",
        Some("https") => "https",
        _ if host.starts_with("localhost") || host.starts_with("127.") => "http",
        _ => "https",
    };
    format!("{}://{}{}", scheme, host, path)
}

fn invite_url(headers: &HeaderMap, token: &str) -> String {
    build_invite_url(
        env::var("DASHBOARD_PUBLIC_URL").ok().as_deref(),
        headers.get("host").and_then(|v| v.to_str().ok()),
        headers
            .get("x-forwarded-proto")
            .and_then(|v| v.to_str().ok()),
        token,
    )
}

#[derive(Deserialize)]
struct InviteCreatePayload {
    #[serde(rename = "worldSlug")]
    world_slug: String,
    #[serde(rename = "targetAccount")]
    target_account: Option<String>,
    #[serde(rename = "ttlHours")]
    ttl_hours: Option<u64>,
    csrf: String,
}

async fn handle_invite_create(
    headers: HeaderMap,
    Json(payload): Json<InviteCreatePayload>,
) -> impl IntoResponse {
    let session_token = match session_cookie_value(&headers) {
        Some(token) => token,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in required."),
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let worlds = invite_worlds();
    if worlds.is_empty() {
        return json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Invites are not configured.",
        );
    }
    let world = match worlds.iter().find(|world| world.slug == payload.world_slug) {
        Some(world) => world,
        None => return json_error(StatusCode::BAD_REQUEST, "Unknown world."),
    };
    if let Some(ttl_hours) = payload.ttl_hours {
        if ttl_hours == 0 || ttl_hours > 24 * 30 {
            return json_error(StatusCode::BAD_REQUEST, "Invalid ttlHours.");
        }
    }
    let target_account = payload
        .target_account
        .as_deref()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let mut body = serde_json::json!({
        "sessionToken": session_token,
        "worldSlug": world.slug,
        "worldName": world.name,
        "address": world.address,
    });
    if let Some(target_account) = target_account {
        body["targetAccount"] = serde_json::Value::String(target_account);
    }
    if let Some(ttl_hours) = payload.ttl_hours {
        body["ttlHours"] = serde_json::json!(ttl_hours);
    }
    match bridge_post("/internal/invites/create", body).await {
        Ok((status, mut value)) if status.is_success() => {
            let token = value
                .get("token")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if token.is_empty() {
                return json_error(
                    StatusCode::BAD_GATEWAY,
                    "Internal bridge did not issue an invite.",
                );
            }
            value["url"] = serde_json::Value::String(invite_url(&headers, &token));
            (status, Json(value)).into_response()
        }
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

async fn handle_invite_list(headers: HeaderMap) -> impl IntoResponse {
    let session_token = match session_cookie_value(&headers) {
        Some(token) => token,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in required."),
    };
    match bridge_post(
        "/internal/invites/list",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
    {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

#[derive(Deserialize)]
struct InviteRevokePayload {
    id: serde_json::Value,
    csrf: String,
}

async fn handle_invite_revoke(
    headers: HeaderMap,
    Json(payload): Json<InviteRevokePayload>,
) -> impl IntoResponse {
    let session_token = match session_cookie_value(&headers) {
        Some(token) => token,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in required."),
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    match bridge_post(
        "/internal/invites/revoke",
        serde_json::json!({ "sessionToken": session_token, "id": payload.id }),
    )
    .await
    {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

async fn handle_invite_page(headers: HeaderMap, Path(token): Path<String>) -> impl IntoResponse {
    let i18n = get_locale(&headers);
    let result = bridge_post(
        "/internal/invites/resolve",
        serde_json::json!({ "token": token }),
    )
    .await;
    match result {
        Ok((status, value)) if status.is_success() => {
            let from_account = value
                .get("fromAccount")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let world_name = value
                .get("worldName")
                .and_then(|v| v.as_str())
                .filter(|v| !v.is_empty())
                .or_else(|| value.get("worldSlug").and_then(|v| v.as_str()))
                .unwrap_or("")
                .to_string();
            let intro = i18n
                .invite_page_intro
                .replace("{from}", &from_account)
                .replace("{world}", &world_name);
            let template = InviteTemplate {
                i18n,
                valid: true,
                intro,
                from_account,
                world_name,
                address: value
                    .get("address")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                target_account: value
                    .get("targetAccount")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                expires_utc: value
                    .get("expiresUtc")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                error_title: String::new(),
                error_desc: String::new(),
            };
            (StatusCode::OK, Html(template.render().unwrap())).into_response()
        }
        Ok((status, _)) if status == StatusCode::NOT_FOUND => {
            let template = InviteTemplate {
                error_title: i18n.invite_invalid_title.clone(),
                error_desc: i18n.invite_invalid_desc.clone(),
                i18n,
                valid: false,
                intro: String::new(),
                from_account: String::new(),
                world_name: String::new(),
                address: String::new(),
                target_account: String::new(),
                expires_utc: String::new(),
            };
            (StatusCode::NOT_FOUND, Html(template.render().unwrap())).into_response()
        }
        Ok((status, _)) => {
            warn!("Invite resolve failed with status {}", status);
            let template = InviteTemplate {
                error_title: i18n.invite_unavailable_title.clone(),
                error_desc: i18n.invite_unavailable_desc.clone(),
                i18n,
                valid: false,
                intro: String::new(),
                from_account: String::new(),
                world_name: String::new(),
                address: String::new(),
                target_account: String::new(),
                expires_utc: String::new(),
            };
            (StatusCode::BAD_GATEWAY, Html(template.render().unwrap())).into_response()
        }
        Err(_) => {
            let template = InviteTemplate {
                error_title: i18n.invite_unavailable_title.clone(),
                error_desc: i18n.invite_unavailable_desc.clone(),
                i18n,
                valid: false,
                intro: String::new(),
                from_account: String::new(),
                world_name: String::new(),
                address: String::new(),
                target_account: String::new(),
                expires_utc: String::new(),
            };
            (StatusCode::BAD_GATEWAY, Html(template.render().unwrap())).into_response()
        }
    }
}

fn session_token_or_401(
    headers: &HeaderMap,
) -> Result<String, axum::response::Response> {
    session_cookie_value(headers)
        .ok_or_else(|| json_error(StatusCode::UNAUTHORIZED, "Sign in required."))
}

async fn bridge_passthrough(
    path: &str,
    body: serde_json::Value,
) -> axum::response::Response {
    match bridge_post(path, body).await {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

async fn handle_notification_list(headers: HeaderMap) -> impl IntoResponse {
    let session_token = match session_token_or_401(&headers) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    bridge_passthrough(
        "/internal/notifications/list",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
}

#[derive(Deserialize)]
struct NotificationReadPayload {
    id: Option<serde_json::Value>,
    csrf: String,
}

async fn handle_notification_read(
    headers: HeaderMap,
    Json(payload): Json<NotificationReadPayload>,
) -> impl IntoResponse {
    let session_token = match session_token_or_401(&headers) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let mut body = serde_json::json!({ "sessionToken": session_token });
    if let Some(id) = payload.id {
        body["id"] = id;
    }
    bridge_passthrough("/internal/notifications/read", body).await
}

#[derive(Deserialize)]
struct ProfileQuery {
    account: Option<String>,
}

async fn handle_profile_get(
    headers: HeaderMap,
    Query(query): Query<ProfileQuery>,
) -> impl IntoResponse {
    let session_token = match session_token_or_401(&headers) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    let mut body = serde_json::json!({ "sessionToken": session_token });
    if let Some(account) = query
        .account
        .as_deref()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    {
        body["account"] = serde_json::Value::String(account);
    }
    bridge_passthrough("/internal/profile/get", body).await
}

#[derive(Deserialize)]
struct ProfileUpdatePayload {
    #[serde(rename = "displayName")]
    display_name: String,
    bio: String,
    #[serde(rename = "avatarName")]
    avatar_name: String,
    visibility: Option<String>,
    csrf: String,
}

async fn handle_profile_update(
    headers: HeaderMap,
    Json(payload): Json<ProfileUpdatePayload>,
) -> impl IntoResponse {
    let session_token = match session_token_or_401(&headers) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let display_name = payload.display_name.trim().to_string();
    let bio = payload.bio.trim().to_string();
    let avatar_name = payload.avatar_name.trim().to_string();
    let visibility = payload
        .visibility
        .as_deref()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "friends".to_string());
    if !matches!(visibility.as_str(), "public" | "friends" | "private") {
        return json_error(StatusCode::BAD_REQUEST, "Invalid visibility.");
    }
    if display_name.chars().count() > 64
        || bio.chars().count() > 1000
        || avatar_name.chars().count() > 128
    {
        return json_error(StatusCode::BAD_REQUEST, "Profile field is too long.");
    }
    bridge_passthrough(
        "/internal/profile/update",
        serde_json::json!({
            "sessionToken": session_token,
            "displayName": display_name,
            "bio": bio,
            "avatarName": avatar_name,
            "visibility": visibility,
        }),
    )
    .await
}


async fn handle_public_profile_page(
    headers: HeaderMap,
    Path(account): Path<String>,
) -> impl IntoResponse {
    let i18n = get_locale(&headers);
    let session_token = session_cookie_value(&headers).unwrap_or_default();
    let result = bridge_post(
        "/internal/profile/public",
        serde_json::json!({
            "account": account,
            "sessionToken": session_token,
        }),
    )
    .await;
    let invite_worlds = invite_worlds()
        .iter()
        .map(|world| InviteWorldOption {
            slug: world.slug.clone(),
            name: world.name.clone(),
        })
        .collect();
    match result {
        Ok((status, value)) if status.is_success() => {
            let logged_in = value
                .get("loggedIn")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let csrf_token = if logged_in {
                csrf_token_for_session(&session_token)
            } else {
                String::new()
            };
            let template = ProfileTemplate {
                i18n,
                valid: true,
                account: value
                    .get("account")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                display_name: value
                    .get("displayName")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                bio: value
                    .get("bio")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                avatar_name: value
                    .get("avatarName")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                logged_in,
                is_self: value
                    .get("isSelf")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                is_friend: value
                    .get("isFriend")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                csrf_token,
                invite_worlds,
            };
            Html(template.render().unwrap()).into_response()
        }
        _ => {
            let template = ProfileTemplate {
                i18n,
                valid: false,
                account: String::new(),
                display_name: String::new(),
                bio: String::new(),
                avatar_name: String::new(),
                logged_in: false,
                is_self: false,
                is_friend: false,
                csrf_token: String::new(),
                invite_worlds: Vec::new(),
            };
            (
                StatusCode::NOT_FOUND,
                Html(template.render().unwrap()),
            )
                .into_response()
        }
    }
}

async fn handle_block_list(headers: HeaderMap) -> impl IntoResponse {
    let session_token = match session_token_or_401(&headers) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    bridge_passthrough(
        "/internal/blocks/list",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
}

async fn block_change(
    headers: HeaderMap,
    payload: FriendChangePayload,
    bridge_path: &str,
) -> axum::response::Response {
    let session_token = match session_token_or_401(&headers) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let account = payload.account.trim().to_string();
    if account.is_empty() {
        return json_error(StatusCode::BAD_REQUEST, "Account is required.");
    }
    bridge_passthrough(
        bridge_path,
        serde_json::json!({ "sessionToken": session_token, "account": account }),
    )
    .await
}

async fn handle_block_add(
    headers: HeaderMap,
    Json(payload): Json<FriendChangePayload>,
) -> impl IntoResponse {
    block_change(headers, payload, "/internal/blocks/add").await
}

async fn handle_block_remove(
    headers: HeaderMap,
    Json(payload): Json<FriendChangePayload>,
) -> impl IntoResponse {
    block_change(headers, payload, "/internal/blocks/remove").await
}

#[derive(Deserialize)]
struct ReportCreatePayload {
    account: String,
    reason: String,
    csrf: String,
}

async fn handle_report_create(
    headers: HeaderMap,
    Json(payload): Json<ReportCreatePayload>,
) -> impl IntoResponse {
    let session_token = match session_token_or_401(&headers) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let account = payload.account.trim().to_string();
    let reason = payload.reason.trim().to_string();
    if account.is_empty() || reason.is_empty() {
        return json_error(
            StatusCode::BAD_REQUEST,
            "Account and reason are required.",
        );
    }
    if reason.chars().count() > 1000 {
        return json_error(StatusCode::BAD_REQUEST, "Reason is too long.");
    }
    bridge_passthrough(
        "/internal/reports/create",
        serde_json::json!({
            "sessionToken": session_token,
            "account": account,
            "reason": reason,
        }),
    )
    .await
}

async fn handle_world_list(headers: HeaderMap) -> impl IntoResponse {
    if let Err(resp) = session_token_or_401(&headers) {
        return resp;
    }
    let worlds = invite_worlds();
    if worlds.is_empty() {
        return json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Invites are not configured.",
        );
    }
    let mut tasks = tokio::task::JoinSet::new();
    for world in &worlds {
        let world = world.clone();
        let slug = world.slug.clone();
        tasks.spawn(async move {
            let result = fetch_world_player_uuids(world).await;
            (slug, result)
        });
    }
    let mut counts: std::collections::HashMap<String, Option<usize>> =
        std::collections::HashMap::new();
    while let Some(joined) = tasks.join_next().await {
        match joined {
            Ok((slug, Ok(uuids))) => {
                counts.insert(slug, Some(uuids.len()));
            }
            Ok((slug, Err(e))) => {
                warn!("Failed to fetch players for world {}: {}", slug, e);
                counts.insert(slug, None);
            }
            Err(e) => {
                warn!("Player fetch task failed: {}", e);
            }
        }
    }
    let entries: Vec<serde_json::Value> = worlds
        .iter()
        .map(|world| {
            let count = counts.get(&world.slug).copied().flatten();
            serde_json::json!({
                "slug": world.slug,
                "name": world.name,
                "address": world.address,
                "players": count,
                "unknown": count.is_none(),
            })
        })
        .collect();
    (StatusCode::OK, Json(serde_json::json!({ "worlds": entries }))).into_response()
}

async fn handle_event_list(headers: HeaderMap) -> impl IntoResponse {
    let session_token = match session_token_or_401(&headers) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    bridge_passthrough(
        "/internal/events/list",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
}

#[derive(Deserialize)]
struct EventCreatePayload {
    title: String,
    description: Option<String>,
    #[serde(rename = "worldSlug")]
    world_slug: String,
    #[serde(rename = "startsUtc")]
    starts_utc: String,
    csrf: String,
}

async fn handle_event_create(
    headers: HeaderMap,
    Json(payload): Json<EventCreatePayload>,
) -> impl IntoResponse {
    let session_token = match session_token_or_401(&headers) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    let worlds = invite_worlds();
    if worlds.is_empty() {
        return json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Invites are not configured.",
        );
    }
    let world = match worlds.iter().find(|world| world.slug == payload.world_slug) {
        Some(world) => world,
        None => return json_error(StatusCode::BAD_REQUEST, "Unknown world."),
    };
    let title = payload.title.trim().to_string();
    let description = payload
        .description
        .as_deref()
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let starts_utc = payload.starts_utc.trim().to_string();
    if title.is_empty() || starts_utc.is_empty() {
        return json_error(
            StatusCode::BAD_REQUEST,
            "Title and startsUtc are required.",
        );
    }
    if title.chars().count() > 120 || description.chars().count() > 2000 {
        return json_error(StatusCode::BAD_REQUEST, "Event field is too long.");
    }
    bridge_passthrough(
        "/internal/events/create",
        serde_json::json!({
            "sessionToken": session_token,
            "title": title,
            "description": description,
            "worldSlug": world.slug,
            "worldName": world.name,
            "address": world.address,
            "startsUtc": starts_utc,
        }),
    )
    .await
}

#[derive(Deserialize)]
struct EventDeletePayload {
    id: serde_json::Value,
    csrf: String,
}

async fn handle_event_delete(
    headers: HeaderMap,
    Json(payload): Json<EventDeletePayload>,
) -> impl IntoResponse {
    let session_token = match session_token_or_401(&headers) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    bridge_passthrough(
        "/internal/events/delete",
        serde_json::json!({ "sessionToken": session_token, "id": payload.id }),
    )
    .await
}

#[derive(Deserialize)]
struct EventRsvpPayload {
    id: serde_json::Value,
    join: bool,
    csrf: String,
}

async fn handle_event_rsvp(
    headers: HeaderMap,
    Json(payload): Json<EventRsvpPayload>,
) -> impl IntoResponse {
    let session_token = match session_token_or_401(&headers) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    bridge_passthrough(
        "/internal/events/rsvp",
        serde_json::json!({
            "sessionToken": session_token,
            "id": payload.id,
            "join": payload.join,
        }),
    )
    .await
}

async fn handle_upload_page(headers: HeaderMap) -> impl IntoResponse {
    let session_token = match session_cookie_value(&headers) {
        Some(token) => token,
        None => return axum::response::Redirect::to("/login").into_response(),
    };
    match bridge_post(
        "/internal/session/whoami",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
    {
        Ok((status, value)) if status.is_success() => {
            let account = value
                .get("account")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let csrf_token = csrf_token_for_session(&session_token);
            let i18n = get_locale(&headers);
            Html(
                UploadTemplate {
                    i18n,
                    account,
                    csrf_token,
                }
                .render()
                .unwrap(),
            )
            .into_response()
        }
        // Expired or revoked session (or bridge down): back to sign-in.
        _ => axum::response::Redirect::to("/login").into_response(),
    }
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

async fn handle_upload(headers: HeaderMap, mut multipart: Multipart) -> impl IntoResponse {
    let mut account = String::new();
    let mut ticket = String::new();
    let mut mode_raw = String::new();
    let mut bundle_password = String::new();
    let mut csrf = String::new();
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
                    "csrf" => csrf = field.text().await.unwrap_or_default(),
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
    // Two ways in: a signed-in session cookie (the split sign-in/upload
    // pages) or the legacy form ticket. With a session, the account and a
    // fresh single-use ticket come from the bridge; the form's account /
    // ticket fields are ignored, so a session can never upload as someone
    // else. Session requests also need a same-origin Origin and the
    // per-session CSRF token.
    let session_token = session_cookie_value(&headers);
    if session_token.is_none() && (account.trim().is_empty() || ticket.is_empty()) {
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
    if let Some(session_token) = session_token {
        if !origin_ok(&headers) {
            return json_error(StatusCode::FORBIDDEN, "Cross-origin request refused.");
        }
        // Session validity first, so an expired/revoked session is a 401
        // (the page sends the user back to sign-in), then the CSRF token.
        match bridge_post(
            "/internal/session/whoami",
            serde_json::json!({ "sessionToken": session_token }),
        )
        .await
        {
            Ok((status, _)) if status.is_success() => {}
            Ok((status, _)) if status == StatusCode::UNAUTHORIZED => {
                return json_error(StatusCode::UNAUTHORIZED, "Invalid or expired session.");
            }
            Ok((status, value)) => return (status, Json(value)).into_response(),
            Err(e) => {
                error!("Failed to reach the internal bridge for a session check: {}", e);
                return json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable.");
            }
        }
        if !csrf_matches(&session_token, &csrf) {
            return json_error(StatusCode::FORBIDDEN, "Invalid CSRF token.");
        }
        // Mint this upload's single-use ticket against the live session.
        // An expired or revoked session is a 401 here, before any relay.
        match bridge_post(
            "/internal/session/ticket",
            serde_json::json!({ "sessionToken": session_token }),
        )
        .await
        {
            Ok((status, value)) if status.is_success() => {
                ticket = value
                    .get("ticket")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                account = value
                    .get("account")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if ticket.is_empty() || account.is_empty() {
                    return json_error(StatusCode::BAD_GATEWAY, "Internal bridge did not issue a ticket.");
                }
                remember_issued_ticket(&ticket);
                if !consume_issued_ticket(&ticket) {
                    return json_error(StatusCode::UNAUTHORIZED, "Invalid account or password.");
                }
            }
            Ok((status, _)) if status == StatusCode::UNAUTHORIZED => {
                return json_error(StatusCode::UNAUTHORIZED, "Invalid or expired session.");
            }
            Ok((status, value)) => return (status, Json(value)).into_response(),
            Err(e) => {
                error!("Failed to reach the internal bridge for a session ticket: {}", e);
                return json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable.");
            }
        }
    } else if !consume_issued_ticket(&ticket) {
        // Legacy path: the ticket must be one this dashboard handed out
        // after a successful verification; a forged or replayed ticket
        // stops here, before the relay.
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

// ---------------------------------------------------------------------------
// Equivalence-credential approvals + Authentik entry (stage-1 prototype).
//
// Approval on this dashboard replaces existing-device approval (decision
// 2026-12-29): a signed-in session approves or rejects equivalence
// requests and Authentik link requests, entering the short-lived code the
// requester was shown. The bridge inside the server process remains the
// authority: it checks the session, the code and the account match, tiers
// scope/roles by the session's amr, and issues the credential. This
// dashboard never sees a credential and cannot mint one.
//
// Authentik login is an entry point only: authorization code flow + PKCE
// here, ID-token verification and the subject ledger in AccountServ. The
// password login above keeps working alongside it.
//
// Configuration (environment variables):
//   AUTHENTIK_AUTHORIZE_URL  e.g. https://oauth.example.com/application/o/authorize/
//   AUTHENTIK_TOKEN_URL      e.g. https://oauth.example.com/application/o/token/
//   AUTHENTIK_CLIENT_ID / AUTHENTIK_CLIENT_SECRET
//   DASHBOARD_PUBLIC_URL     public base URL of this dashboard, used to
//                            build the exact redirect URI
// ---------------------------------------------------------------------------

fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

async fn require_session(
    headers: &HeaderMap,
) -> Option<(String, String, String)> {
    // Returns (session token, account, amr) for a live bridge session.
    let session_token = session_cookie_value(headers)?;
    let (status, value) = bridge_post(
        "/internal/session/whoami",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
    .ok()?;
    if !status.is_success() {
        return None;
    }
    let account = value.get("account")?.as_str()?.to_string();
    let amr = value
        .get("amr")
        .and_then(|v| v.as_str())
        .unwrap_or("password")
        .to_string();
    Some((session_token, account, amr))
}

fn check_csrf_and_origin(
    headers: &HeaderMap,
    session_token: &str,
    supplied: &str,
) -> Result<(), axum::response::Response> {
    if !origin_ok(headers) {
        return Err(json_error(
            StatusCode::FORBIDDEN,
            "Cross-origin request refused.",
        ));
    }
    if !csrf_matches(session_token, supplied) {
        return Err(json_error(StatusCode::FORBIDDEN, "Invalid CSRF token."));
    }
    Ok(())
}

async fn handle_approvals_page(headers: HeaderMap) -> impl IntoResponse {
    let (session_token, account, amr) = match require_session(&headers).await {
        Some(v) => v,
        None => return axum::response::Redirect::to("/login").into_response(),
    };
    let (_, list) = bridge_post(
        "/internal/equiv/requests",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
    .unwrap_or((StatusCode::BAD_GATEWAY, serde_json::json!({})));
    let (_, link) = bridge_post(
        "/internal/oidc/link/status",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
    .unwrap_or((StatusCode::BAD_GATEWAY, serde_json::json!({})));
    let (_, session_list) = bridge_post(
        "/internal/equiv/sessions",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
    .unwrap_or((StatusCode::BAD_GATEWAY, serde_json::json!({})));
    let linked = link
        .get("linked")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let csrf = csrf_token_for_session(&session_token);
    let i18n = get_locale(&headers);

    let mut rows = String::new();
    if let Some(requests) = list.get("requests").and_then(|v| v.as_array()) {
        for r in requests {
            let id = r.get("requestId").and_then(|v| v.as_str()).unwrap_or("");
            let did = r
                .get("presentedDid")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let scope = r.get("scope").and_then(|v| v.as_str()).unwrap_or("");
            rows.push_str(&format!(
                "<li><div class=\"request\"><code>{}</code>\
                 <span class=\"muted\">scope: {}</span></div>\
                 <div class=\"flex\">\
                 <input id=\"code-{id}\" placeholder=\"{code_placeholder}\" autocomplete=\"off\"> \
                 <button onclick=\"decide('/approvals/approve','{id}')\">{approve_label}</button> \
                 <button class=\"danger\" onclick=\"decide('/approvals/reject','{id}')\">{reject_label}</button></div></li>",
                html_escape(did),
                html_escape(scope),
                id = html_escape(id),
                code_placeholder = html_escape(&i18n.approvals_code_placeholder),
                approve_label = html_escape(&i18n.approvals_approve),
                reject_label = html_escape(&i18n.approvals_reject),
            ));
        }
    }
    if rows.is_empty() {
        rows = format!(
            "<li class=\"muted\">{}</li>",
            html_escape(&i18n.approvals_none)
        );
    }
    let mut session_rows = String::new();
    if let Some(sessions) = session_list.get("sessions").and_then(|v| v.as_array()) {
        for sess in sessions {
            let jti = sess.get("jti").and_then(|v| v.as_str()).unwrap_or("");
            let did = sess.get("did").and_then(|v| v.as_str()).unwrap_or("");
            let scope = sess.get("scope").and_then(|v| v.as_str()).unwrap_or("");
            let expires = sess
                .get("expiresAtUnix")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            session_rows.push_str(&format!(
                "<li><div class=\"request\"><code>{}</code>\
                 <span class=\"muted\">scope: {} / {}: <span class=\"exp\" data-ts=\"{}\"></span></span></div>\
                 <div class=\"flex\"><button class=\"danger\" onclick=\"endSession('{}')\">{}</button></div></li>",
                html_escape(did),
                html_escape(scope),
                html_escape(&i18n.approvals_session_expires),
                expires,
                html_escape(jti),
                html_escape(&i18n.approvals_revoke),
            ));
        }
    }
    if session_rows.is_empty() {
        session_rows = format!(
            "<li class=\"muted\">{}</li>",
            html_escape(&i18n.approvals_sessions_none)
        );
    }
    let link_section = if linked {
        format!(
            "<p class=\"muted\">{}</p>\
             <div class=\"flex\"><button class=\"danger\" onclick=\"post('/link/unlink',{{}})\">{}</button></div>",
            html_escape(&i18n.approvals_linked),
            html_escape(&i18n.approvals_unlink),
        )
    } else {
        format!(
            "<p class=\"muted\">{}</p><div class=\"flex\">\
             <input id=\"link-id\" placeholder=\"{}\" autocomplete=\"off\"> \
             <input id=\"link-code\" placeholder=\"{}\" autocomplete=\"off\"> \
             <button onclick=\"linkApprove()\">{}</button></div>",
            html_escape(&i18n.approvals_unlinked),
            html_escape(&i18n.approvals_link_id_placeholder),
            html_escape(&i18n.approvals_code_placeholder),
            html_escape(&i18n.approvals_link_approve),
        )
    };
    Html(format!(
        "<!DOCTYPE html><html lang=\"{lang}\"><head><meta charset=\"UTF-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{title}</title><style>\
         :root {{ color-scheme: light; --bg:#f3f6fb; --panel:#fff; --text:#172033; --muted:#64748b; --line:#dbe3ef; --primary:#2563eb; --danger:#dc2626; }}\
         * {{ box-sizing:border-box; }}\
         body {{ font-family:system-ui,-apple-system,BlinkMacSystemFont,\"Segoe UI\",sans-serif; margin:0; padding:24px; background:var(--bg); color:var(--text); }}\
         .container {{ max-width:640px; margin:auto; }}\
         .topbar {{ display:flex; align-items:center; justify-content:space-between; gap:16px; flex-wrap:wrap; margin-bottom:20px; }}\
         h1 {{ margin:0; font-size:clamp(1.4rem,3vw,2rem); }}\
         h2 {{ font-size:1.05rem; margin:0 0 12px; }}\
         .section {{ background:var(--panel); padding:20px; border:1px solid var(--line); border-radius:12px; margin-bottom:20px; box-shadow:0 4px 16px #0f172a0a; min-width:0; }}\
         .flex {{ display:flex; gap:10px; align-items:center; flex-wrap:wrap; }}\
         .topbar .flex {{ flex-wrap:wrap; min-width:0; }}\
         .topbar a, .topbar button {{ white-space:nowrap; flex:none; }}\
         .topbar h1 {{ min-width:0; }}\
         .topbar .flex {{ flex:1 1 auto; justify-content:flex-end; }}\
         .flex > * {{ min-width:0; }}\
         button {{ font:inherit; background:var(--primary); color:white; border:0; padding:9px 13px; border-radius:7px; cursor:pointer; white-space:nowrap; }}\
         button.danger {{ background:var(--danger); }}\
         button:hover {{ filter:brightness(.92); }}\
         button:focus-visible, a:focus-visible {{ outline:2px solid #93c5fd; outline-offset:2px; }}\
         input {{ font:inherit; border:1px solid #cbd5e1; border-radius:7px; padding:9px 10px; background:white; color:inherit; flex:1 1 160px; min-width:0; }}\
         input:focus {{ outline:2px solid #93c5fd; outline-offset:2px; }}\
         .muted {{ color:var(--muted); font-size:.88rem; }}\
         p {{ margin:0 0 12px; }}\
         .section > p:last-child {{ margin-bottom:0; }}\
         ul {{ list-style:none; margin:0; padding:0; }}\
         li {{ display:flex; flex-direction:column; gap:10px; padding:12px 0; border-bottom:1px solid var(--line); }}\
         li:first-child {{ padding-top:0; }}\
         li:last-child {{ border-bottom:0; padding-bottom:0; }}\
         .request {{ display:flex; flex-direction:column; gap:4px; min-width:0; }}\
         code {{ font-size:.88rem; overflow-wrap:anywhere; word-break:break-word; }}\
         .notice {{ padding:10px 12px; border-radius:8px; background:#eff6ff; color:#1d4ed8; margin:10px 0; white-space:pre-wrap; overflow-wrap:anywhere; word-break:break-word; }}\
         .notice:empty {{ display:none; }}\
         @media(max-width:800px) {{ body{{padding:12px}}.section{{padding:15px}}.topbar{{flex-direction:column;align-items:flex-start}}.topbar .flex{{justify-content:flex-start;width:100%}} }}\
         </style></head><body><div class=\"container\">\
         <header class=\"topbar\">\
         <h1>✅ {title}</h1>\
         <div class=\"flex\"><span class=\"muted\">{account} {logged_in} {amr})</span>\
         <a href=\"/mypage\">{to_mypage}</a><a href=\"/upload\">{to_upload}</a>\
         </div></header>\
         <section class=\"section\"><h2>{pending}</h2><ul>{rows}</ul></section>\
         <section class=\"section\"><h2>{link_title}</h2>{link_section}</section>\
         <section class=\"section\"><h2>{revoke_title}</h2><p class=\"muted\">{sessions_desc}</p><ul>{session_rows}</ul></section>\
         <section class=\"section\"><h2>{permanent_title}</h2><p class=\"muted\">{permanent_desc}</p></section>\
         <div id=\"result\" class=\"notice\"></div></div>\
<script>const CSRF_TOKEN = '{csrf}';\
         async function post(path, body) {{\
           body.csrf = CSRF_TOKEN;\
           const r = await fetch(path, {{method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify(body)}});\
           document.getElementById('result').textContent = await r.text();\
           if (r.ok) setTimeout(() => location.reload(), 800);\
         }}\
         function decide(path, id) {{ post(path, {{requestId: id, code: document.getElementById('code-' + id).value}}); }}\
         function linkApprove() {{ post('/link/approve', {{linkId: document.getElementById('link-id').value, code: document.getElementById('link-code').value}}); }}\
         function endSession(jti) {{ post('/approvals/revoke', {{jti: jti}}); }}
         document.querySelectorAll('.exp').forEach(function(el) {{ var ts = parseInt(el.dataset.ts, 10); if (ts > 0) el.textContent = new Date(ts * 1000).toLocaleString(); }});\
         </script></body></html>",
        lang = if i18n.approvals_title == "同等証明の承認" { "ja" } else { "en" },
        title = html_escape(&i18n.approvals_title),
        account = html_escape(&account),
        logged_in = html_escape(&i18n.approvals_logged_in),
        amr = html_escape(&amr),
        pending = html_escape(&i18n.approvals_pending),
        rows = rows,
        link_title = html_escape(&i18n.approvals_link_title),
        link_section = link_section,
        revoke_title = html_escape(&i18n.approvals_revoke_title),
        sessions_desc = html_escape(&i18n.approvals_sessions_desc),
        session_rows = session_rows,
        permanent_title = html_escape(&i18n.approvals_permanent_title),
        permanent_desc = html_escape(&i18n.approvals_permanent_desc),
        to_mypage = html_escape(&i18n.approvals_to_mypage),
        to_upload = html_escape(&i18n.approvals_to_upload),
        csrf = csrf,
    ))
    .into_response()
}

#[derive(Deserialize)]
struct ApprovalDecidePayload {
    #[serde(rename = "requestId")]
    request_id: String,
    code: String,
    csrf: String,
}

async fn approval_decide(
    headers: HeaderMap,
    payload: ApprovalDecidePayload,
    bridge_path: &str,
) -> axum::response::Response {
    let (session_token, _, _) = match require_session(&headers).await {
        Some(v) => v,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in first."),
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    match bridge_post(
        bridge_path,
        serde_json::json!({
            "sessionToken": session_token,
            "requestId": payload.request_id,
            "code": payload.code,
        }),
    )
    .await
    {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(e) => {
            error!("Bridge unreachable for approval: {}", e);
            json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable.")
        }
    }
}

async fn handle_approval_decide(
    headers: HeaderMap,
    Json(payload): Json<ApprovalDecidePayload>,
) -> impl IntoResponse {
    approval_decide(headers, payload, "/internal/equiv/approve").await
}

async fn handle_approval_reject(
    headers: HeaderMap,
    Json(payload): Json<ApprovalDecidePayload>,
) -> impl IntoResponse {
    approval_decide(headers, payload, "/internal/equiv/reject").await
}

#[derive(Deserialize)]
struct RevokePayload {
    jti: String,
    csrf: String,
}

async fn handle_approval_revoke(
    headers: HeaderMap,
    Json(payload): Json<RevokePayload>,
) -> impl IntoResponse {
    let (session_token, _, _) = match require_session(&headers).await {
        Some(v) => v,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in first."),
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    match bridge_post(
        "/internal/equiv/revoke",
        serde_json::json!({ "sessionToken": session_token, "jti": payload.jti }),
    )
    .await
    {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

#[derive(Deserialize)]
struct LinkApprovePayload {
    #[serde(rename = "linkId")]
    link_id: String,
    code: String,
    csrf: String,
}

async fn handle_link_approve(
    headers: HeaderMap,
    Json(payload): Json<LinkApprovePayload>,
) -> impl IntoResponse {
    let (session_token, _, _) = match require_session(&headers).await {
        Some(v) => v,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in first."),
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    match bridge_post(
        "/internal/oidc/link/approve",
        serde_json::json!({
            "sessionToken": session_token,
            "linkId": payload.link_id,
            "code": payload.code,
        }),
    )
    .await
    {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

#[derive(Deserialize)]
struct CsrfPayload {
    csrf: String,
}

async fn handle_link_unlink(
    headers: HeaderMap,
    Json(payload): Json<CsrfPayload>,
) -> impl IntoResponse {
    let (session_token, _, _) = match require_session(&headers).await {
        Some(v) => v,
        None => return json_error(StatusCode::UNAUTHORIZED, "Sign in first."),
    };
    if let Err(resp) = check_csrf_and_origin(&headers, &session_token, &payload.csrf) {
        return resp;
    }
    match bridge_post(
        "/internal/oidc/unlink",
        serde_json::json!({ "sessionToken": session_token }),
    )
    .await
    {
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

// ---- Authentik OIDC entry (authorization code + PKCE) ----

static OIDC_PENDING: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<String, (String, String, std::time::Instant, Option<String>)>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));

fn base64_url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0] as u32,
            *chunk.get(1).unwrap_or(&0) as u32,
            *chunk.get(2).unwrap_or(&0) as u32,
        ];
        let n = (b[0] << 16) | (b[1] << 8) | b[2];
        out.push(ALPHABET[(n >> 18) as usize & 63] as char);
        out.push(ALPHABET[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[n as usize & 63] as char);
        }
    }
    out
}

fn authentik_redirect_uri() -> String {
    format!(
        "{}/login/authentik/callback",
        env::var("DASHBOARD_PUBLIC_URL")
            .unwrap_or_default()
            .trim_end_matches('/')
    )
}

async fn handle_authentik_start(Query(query): Query<LoginPageQuery>) -> impl IntoResponse {
    let authorize_url = env::var("AUTHENTIK_AUTHORIZE_URL").unwrap_or_default();
    let client_id = env::var("AUTHENTIK_CLIENT_ID").unwrap_or_default();
    if authorize_url.is_empty() || client_id.is_empty() {
        return json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Authentik login is not configured.",
        )
        .into_response();
    }
    let state = random_hex_token();
    let nonce = random_hex_token();
    let verifier = random_hex_token();
    let challenge = {
        use sha2::{Digest, Sha256};
        base64_url(&Sha256::digest(verifier.as_bytes()))
    };
    if let Ok(mut map) = OIDC_PENDING.lock() {
        let now = std::time::Instant::now();
        map.retain(|_, (_, _, issued, _)| now.duration_since(*issued).as_secs() < 600);
        map.insert(state.clone(), (verifier, nonce.clone(), now, safe_next_path(query.next.as_deref())));
    }
    let url = format!(
        "{}?response_type=code&client_id={}&redirect_uri={}&scope=openid&state={}&nonce={}&code_challenge={}&code_challenge_method=S256",
        authorize_url,
        urlencoding(&client_id),
        urlencoding(&authentik_redirect_uri()),
        state,
        nonce,
        challenge,
    );
    axum::response::Redirect::to(&url).into_response()
}

fn urlencoding(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

#[derive(Deserialize)]
struct AuthentikCallbackQuery {
    code: Option<String>,
    state: Option<String>,
}

async fn handle_authentik_callback(
    Query(query): Query<AuthentikCallbackQuery>,
) -> impl IntoResponse {
    let (code, state) = match (query.code, query.state) {
        (Some(c), Some(s)) => (c, s),
        _ => return json_error(StatusCode::BAD_REQUEST, "Missing code or state.").into_response(),
    };
    let (verifier, nonce, next_path) = {
        let mut map = match OIDC_PENDING.lock() {
            Ok(m) => m,
            Err(_) => return json_error(StatusCode::INTERNAL_SERVER_ERROR, "State error.").into_response(),
        };
        match map.remove(&state) {
            Some((verifier, nonce, issued, next_path))
                if issued.elapsed().as_secs() < 600 =>
            {
                (verifier, nonce, next_path)
            }
            _ => return json_error(StatusCode::BAD_REQUEST, "Unknown or expired state.").into_response(),
        }
    };
    // Exchange the code. The ID token itself is verified inside
    // AccountServ against the IdP JWKS; this dashboard only forwards it.
    let token_url = env::var("AUTHENTIK_TOKEN_URL").unwrap_or_default();
    let client = reqwest::Client::new();
    let form_body = [
        ("grant_type", "authorization_code".to_string()),
        ("code", code.clone()),
        ("redirect_uri", authentik_redirect_uri()),
        (
            "client_id",
            env::var("AUTHENTIK_CLIENT_ID").unwrap_or_default(),
        ),
        (
            "client_secret",
            env::var("AUTHENTIK_CLIENT_SECRET").unwrap_or_default(),
        ),
        ("code_verifier", verifier.clone()),
    ]
    .iter()
    .map(|(k, v)| format!("{}={}", k, urlencoding(v)))
    .collect::<Vec<_>>()
    .join("&");
    let token_response = client
        .post(&token_url)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(form_body)
        .send()
        .await;
    let id_token = match token_response {
        Ok(resp) if resp.status().is_success() => {
            let value: serde_json::Value = resp.json().await.unwrap_or_default();
            value
                .get("id_token")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        }
        _ => {
            return json_error(StatusCode::BAD_GATEWAY, "Token exchange failed.")
                .into_response()
        }
    };
    if id_token.is_empty() {
        return json_error(StatusCode::BAD_GATEWAY, "No ID token returned.").into_response();
    }
    match bridge_post(
        "/internal/oidc/verify",
        serde_json::json!({ "idToken": id_token, "nonce": nonce }),
    )
    .await
    {
        Ok((status, value)) if status.is_success() => {
            if value.get("status").and_then(|v| v.as_str()) == Some("linked") {
                let session_token = value
                    .get("sessionToken")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let max_age = value
                    .get("sessionExpiresInSeconds")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(12 * 60 * 60);
                if let Ok(mut map) = SESSION_CSRF.lock() {
                    map.insert(
                        session_token.clone(),
                        (random_hex_token(), std::time::Instant::now()),
                    );
                }
                let target = next_path
                    .as_deref()
                    .unwrap_or("/approvals")
                    .to_string();
                let mut response =
                    axum::response::Redirect::to(&target).into_response();
                if let Ok(cookie) = session_cookie_header(&session_token, max_age).parse() {
                    response
                        .headers_mut()
                        .insert(axum::http::header::SET_COOKIE, cookie);
                }
                response
            } else {
                // First time: show the linking code. Approval happens on
                // the approvals page from an existing (password) session.
                let link_id = value.get("linkId").and_then(|v| v.as_str()).unwrap_or("");
                let code = value.get("code").and_then(|v| v.as_str()).unwrap_or("");
                Html(format!(
                    "<!DOCTYPE html><html lang=\"ja\"><head><meta charset=\"UTF-8\">\
                     <title>対応付け</title></head><body><h1>Authentik 対応付け</h1>\
                     <p>まだアカウントと対応付けられていません。パスワードでログインした\
                     <a href=\"/approvals\">承認ページ</a>で、次のリンクIDとコードを入れて\
                     承認してください（10分間有効）。</p>\
                     <p>リンクID: <code>{}</code></p><p>コード: <code>{}</code></p>\
                     </body></html>",
                    html_escape(link_id),
                    html_escape(code),
                ))
                .into_response()
            }
        }
        Ok((status, value)) => (status, Json(value)).into_response(),
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable.")
            .into_response(),
    }
}

// ---- public federation metadata (proxied from the bridge) ----

async fn well_known_proxy(path: &str) -> axum::response::Response {
    let client = reqwest::Client::new();
    match client
        .get(format!("{}{}", bridge_base_url(), path))
        .send()
        .await
    {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::BAD_GATEWAY);
            let text = resp.text().await.unwrap_or_default();
            let value: serde_json::Value =
                serde_json::from_str(&text).unwrap_or_default();
            (status, Json(value)).into_response()
        }
        Err(_) => json_error(StatusCode::BAD_GATEWAY, "Internal bridge is unreachable."),
    }
}

async fn handle_well_known_jwks() -> impl IntoResponse {
    well_known_proxy("/.well-known/jwks.json").await
}

async fn handle_well_known_metadata() -> impl IntoResponse {
    well_known_proxy("/.well-known/basis-equivalence.json").await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_follows_accept_language() {
        let mut headers = HeaderMap::new();
        headers.insert("accept-language", "ja,en;q=0.8".parse().unwrap());
        assert!(get_locale(&headers).status_label.contains("ステータス"));
        let mut headers = HeaderMap::new();
        headers.insert("accept-language", "en-US,en;q=0.9,ja;q=0.8".parse().unwrap());
        assert!(get_locale(&headers).status_label.contains("Status"));
        let headers = HeaderMap::new();
        assert!(get_locale(&headers).status_label.contains("Status"));
    }

    #[test]
    fn safe_next_path_only_allows_profile_pages() {
        assert_eq!(safe_next_path(Some("/u/alice_01")).as_deref(), Some("/u/alice_01"));
        assert_eq!(safe_next_path(Some("https://example.com")), None);
        assert_eq!(safe_next_path(Some("//example.com")), None);
        assert_eq!(safe_next_path(Some("/mypage")), None);
        assert_eq!(safe_next_path(None), None);
    }

    #[test]
    fn invite_worlds_unset_or_invalid_is_empty() {
        assert!(parse_invite_worlds(None).is_empty());
        assert!(parse_invite_worlds(Some("")).is_empty());
        assert!(parse_invite_worlds(Some("not json")).is_empty());
        assert!(parse_invite_worlds(Some("[]")).is_empty());
    }

    #[test]
    fn invite_worlds_parses_entries_and_drops_incomplete() {
        let raw = r#"[
            {"slug":"sankaku","name":"Sankaku","address":"host.example:4297","apiBase":"http://basis:10677","apiKey":"secret"},
            {"slug":"","name":"Broken","address":"host.example:4298","apiBase":"http://basis:10678","apiKey":"secret"}
        ]"#;
        let worlds = parse_invite_worlds(Some(raw));
        assert_eq!(worlds.len(), 1);
        assert_eq!(worlds[0].slug, "sankaku");
        assert_eq!(worlds[0].api_base, "http://basis:10677");
    }

    #[test]
    fn presence_marks_online_offline_and_unknown() {
        let targets = vec![
            ("alice".to_string(), "AAAA".to_string()),
            ("bob".to_string(), "bbbb".to_string()),
        ];
        let mut online = std::collections::HashMap::new();
        online.insert(
            "aaaa".to_string(),
            ("sankaku".to_string(), "Sankaku".to_string()),
        );
        let value = presence_friends_json(&targets, &online, false);
        assert_eq!(value["friends"][0]["online"], true);
        assert_eq!(value["friends"][0]["worldName"], "Sankaku");
        assert_eq!(value["friends"][1]["online"], false);
        assert_eq!(value["friends"][1]["unknown"], false);
        let value = presence_friends_json(&targets, &online, true);
        assert_eq!(value["friends"][1]["unknown"], true);
        assert!(value["friends"][0].get("uuid").is_none());
    }

    #[test]
    fn invite_url_prefers_public_url_then_host() {
        assert_eq!(
            build_invite_url(
                Some("https://dash.example.com/"),
                Some("internal:4000"),
                None,
                "tok en"
            ),
            "https://dash.example.com/invite/tok%20en"
        );
        assert_eq!(
            build_invite_url(None, Some("dash.example.com"), None, "abc"),
            "https://dash.example.com/invite/abc"
        );
        assert_eq!(
            build_invite_url(None, Some("localhost:4000"), None, "abc"),
            "http://localhost:4000/invite/abc"
        );
        assert_eq!(
            build_invite_url(None, Some("dash.example.com"), Some("http"), "abc"),
            "http://dash.example.com/invite/abc"
        );
    }
    #[test]
    fn masked_uri_hides_invite_token_and_query() {
        assert_eq!(masked_uri("/invite/secret-token"), "/invite/<redacted>");
        assert_eq!(masked_uri("/invite/secret-token?x=1"), "/invite/<redacted>");
        assert_eq!(masked_uri("/login/authentik/callback?code=secret"), "/login/authentik/callback");
        assert_eq!(masked_uri("/mypage"), "/mypage");
    }
    #[test]
    fn actor_roles_use_strongest_scope() {
        let roles = parse_actor_roles(&serde_json::json!({
            "global": "member",
            "worlds": { "sankaku": "moderator", "cyberia": "member" }
        }));
        assert!(roles.is_moderator_or_above());
        assert!(!roles.is_admin());
        assert_eq!(roles.label_key(), "moderator");
        let roles = parse_actor_roles(&serde_json::json!({
            "global": "admin",
            "worlds": {}
        }));
        assert!(roles.is_admin());
        let roles = parse_actor_roles(&serde_json::json!({}));
        assert!(!roles.is_moderator_or_above());
        assert_eq!(roles.label_key(), "member");
    }

    #[test]
    fn permission_inputs_are_validated() {
        assert!(valid_scope("*"));
        assert!(valid_scope("sankaku"));
        assert!(!valid_scope(""));
        assert!(!valid_scope("a/b"));
        assert!(valid_target("alice"));
        assert!(!valid_target("  "));
        assert!(valid_reason("spam"));
        assert!(!valid_reason(""));
        assert!(valid_suspension_hours(None));
        assert!(valid_suspension_hours(Some(24)));
        assert!(!valid_suspension_hours(Some(2)));
        assert!(!valid_suspension_hours(Some(-1)));
        assert!(valid_uuid("3f6b2c1e-0000-4000-8000-000000000001"));
        assert!(!valid_uuid(""));
        assert!(!valid_uuid("  "));
        assert!(!valid_uuid(&"a".repeat(257)));
        assert!(!valid_uuid("a\u{7}b"));
        assert!(valid_motd(""));
        assert!(valid_motd("Welcome\nto the world"));
        assert!(!valid_motd(&"a".repeat(257)));
        assert!(!valid_motd("a\tb"));
        assert!(!valid_motd("a\u{1b}b"));
    }

}
