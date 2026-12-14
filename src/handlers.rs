use crate::config::{self, ConfigForm, DnsmasqConfig};
use crate::{html, service};
use axum::{
    extract::{Path, Query, Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config_path: PathBuf,
    pub backup_dir: PathBuf,
    pub user: String,
    pub pass: String,
}

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(dashboard))
        .route("/config", get(config_page).post(save_config))
        .route("/raw", get(raw_page).post(save_raw))
        .route("/leases", get(leases_page))
        .route("/leases/static/add", post(add_static_lease))
        .route("/leases/static/delete", post(delete_static_lease))
        .route("/logs", get(logs_page))
        .route("/backups", get(backups_page))
        .route("/backup/:name", get(download_backup))
        .route("/download", get(download_config))
        .route("/action/:action", post(handle_action))
        .with_state(state.clone())
        .layer(middleware::from_fn_with_state(state, basic_auth))
}

fn unauthorized() -> Response {
    let mut resp = (StatusCode::UNAUTHORIZED, "需要 Basic 认证").into_response();
    resp.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        HeaderValue::from_static("Basic realm=\"dnsmasq-panel\", charset=\"UTF-8\""),
    );
    resp
}

async fn basic_auth(State(state): State<Arc<AppState>>, req: Request, next: Next) -> Response {
    let Some(value) = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    else {
        return unauthorized();
    };

    let Some(encoded) = value
        .strip_prefix("Basic ")
        .or_else(|| value.strip_prefix("basic "))
    else {
        return unauthorized();
    };

    let ok = STANDARD
        .decode(encoded.trim())
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|cred| {
            cred.split_once(':')
                .map(|(u, p)| (u.to_string(), p.to_string()))
        })
        .map(|(u, p)| u == state.user && p == state.pass)
        .unwrap_or(false);

    if ok {
        next.run(req).await
    } else {
        unauthorized()
    }
}

fn server_error<E: std::fmt::Display>(e: E) -> (StatusCode, String) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        format!("内部错误: {}", e),
    )
}

fn redirect_with(path: &str, msg: &str, err: bool) -> Redirect {
    let location = format!(
        "{}?msg={}&err={}",
        path,
        urlencoding::encode(msg),
        if err { 1 } else { 0 }
    );
    Redirect::to(&location)
}

fn notice<'a>(q: &'a HashMap<String, String>) -> (Option<&'a String>, bool) {
    (
        q.get("msg"),
        q.get("err").map(|v| v == "1").unwrap_or(false),
    )
}

fn write_checked(
    state: &AppState,
    content: &str,
    redirect_path: &str,
    success_msg: &str,
) -> Result<Redirect, (StatusCode, String)> {
    let backup =
        config::create_backup(&state.config_path, &state.backup_dir).map_err(server_error)?;
    config::write_atomic(&state.config_path, content).map_err(server_error)?;

    match service::test_config(&state.config_path.to_string_lossy()) {
        Ok(result) if result.success => Ok(redirect_with(redirect_path, success_msg, false)),
        Ok(result) => {
            let _ = config::restore_backup(&state.config_path, &backup);
            Ok(redirect_with(
                redirect_path,
                &format!("配置测试失败，已自动回滚：{}", result.output),
                true,
            ))
        }
        Err(e) => {
            let _ = config::restore_backup(&state.config_path, &backup);
            Err(server_error(format!(
                "配置已回滚，无法执行 dnsmasq 测试: {}",
                e
            )))
        }
    }
}

async fn dashboard(
    State(state): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let config_text = config::read_raw(&state.config_path).map_err(server_error)?;
    let cfg = config::parse_config(&config_text);
    let status = service::service_status();
    let logs = service::recent_logs();
    let preview = logs.lines().take(40).collect::<Vec<_>>().join("\n");
    let (msg, err) = notice(&q);

    Ok(Html(html::dashboard(
        &status,
        &state.config_path.to_string_lossy(),
        &cfg,
        &preview,
        msg,
        err,
    )))
}

async fn config_page(
    State(state): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let cfg = config::load_from_file(&state.config_path).map_err(server_error)?;
    let (msg, err) = notice(&q);
    Ok(Html(html::config_form(&cfg, msg, err)))
}

async fn save_config(
    State(state): State<Arc<AppState>>,
    Form(form): Form<ConfigForm>,
) -> Result<Redirect, (StatusCode, String)> {
    let cfg: DnsmasqConfig = form.into();
    let content = config::render_config(&cfg);

    write_checked(
        &state,
        &content,
        "/config",
        "配置已保存，并通过 dnsmasq 语法测试。",
    )
}

async fn raw_page(
    State(state): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let content = config::read_raw(&state.config_path).map_err(server_error)?;
    let (msg, err) = notice(&q);
    Ok(Html(html::raw_form(
        &state.config_path.to_string_lossy(),
        &content,
        msg,
        err,
    )))
}

#[derive(Debug, Deserialize)]
struct RawForm {
    content: String,
}

async fn save_raw(
    State(state): State<Arc<AppState>>,
    Form(form): Form<RawForm>,
) -> Result<Redirect, (StatusCode, String)> {
    write_checked(
        &state,
        &form.content,
        "/raw",
        "原始配置已保存，并通过 dnsmasq 语法测试。",
    )
}

async fn leases_page(
    State(state): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let cfg = config::load_from_file(&state.config_path).map_err(server_error)?;
    // 配置里没写 dhcp-leasefile 时，dnsmasq 使用 Debian 默认路径
    let lease_file = if cfg.lease_file.trim().is_empty() {
        "/var/lib/misc/dnsmasq.leases".to_string()
    } else {
        cfg.lease_file.clone()
    };
    let leases = service::dhcp_leases(&lease_file).map_err(server_error)?;
    let (msg, err) = notice(&q);
    Ok(Html(html::leases_page(
        &lease_file,
        &leases,
        &cfg.dhcp_hosts,
        &cfg.dhcp_hosts6,
        msg,
        err,
    )))
}

#[derive(Debug, Deserialize)]
struct StaticAddForm {
    entry: String,
    family: String,
}

async fn add_static_lease(
    State(state): State<Arc<AppState>>,
    Form(form): Form<StaticAddForm>,
) -> Result<Redirect, (StatusCode, String)> {
    let entry = form.entry.trim().to_string();
    if entry.is_empty() {
        return Ok(redirect_with("/leases", "静态租约不能为空。", true));
    }

    let mut cfg = config::load_from_file(&state.config_path).map_err(server_error)?;
    let use_v6 = match form.family.as_str() {
        "v6" => true,
        "v4" => false,
        _ => config::is_ipv6_host(&entry),
    };

    if use_v6 {
        cfg.dhcp_hosts6.push(entry);
    } else {
        cfg.dhcp_hosts.push(entry);
    }

    let content = config::render_config(&cfg);
    write_checked(
        &state,
        &content,
        "/leases",
        "静态租约已添加，并通过 dnsmasq 语法测试。",
    )
}

#[derive(Debug, Deserialize)]
struct StaticDeleteForm {
    family: String,
    index: usize,
}

async fn delete_static_lease(
    State(state): State<Arc<AppState>>,
    Form(form): Form<StaticDeleteForm>,
) -> Result<Redirect, (StatusCode, String)> {
    let mut cfg = config::load_from_file(&state.config_path).map_err(server_error)?;
    let target = if form.family == "v6" {
        &mut cfg.dhcp_hosts6
    } else {
        &mut cfg.dhcp_hosts
    };

    if form.index >= target.len() {
        return Ok(redirect_with("/leases", "静态租约不存在或已被删除。", true));
    }
    target.remove(form.index);

    let content = config::render_config(&cfg);
    write_checked(
        &state,
        &content,
        "/leases",
        "静态租约已删除，并通过 dnsmasq 语法测试。",
    )
}

async fn logs_page(
    Query(q): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let logs = service::recent_logs();
    let (msg, err) = notice(&q);
    Ok(Html(html::logs_page(&logs, msg, err)))
}

async fn backups_page(
    State(state): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(&state.backup_dir) {
        for entry in entries.flatten() {
            if entry.path().is_file() {
                if let Some(name) = entry.file_name().to_str() {
                    files.push(name.to_string());
                }
            }
        }
    }
    files.sort_by(|a, b| b.cmp(a));
    let (msg, err) = notice(&q);
    Ok(Html(html::backups_page(&files, msg, err)))
}

async fn download_config(
    State(state): State<Arc<AppState>>,
) -> Result<Response, (StatusCode, String)> {
    let content = config::read_raw(&state.config_path).map_err(server_error)?;
    let mut resp = content.into_response();
    resp.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"dnsmasq.conf\""),
    );
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    Ok(resp)
}

async fn download_backup(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
) -> Result<Response, (StatusCode, String)> {
    if name.contains('/') || name.contains('\\') || name.contains("..") || name.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "非法备份文件名".to_string()));
    }

    let path = state.backup_dir.join(&name);
    let bytes = fs::read(&path).map_err(|_| (StatusCode::NOT_FOUND, "备份不存在".to_string()))?;
    let disposition = format!("attachment; filename=\"{}\"", name.replace('"', ""));
    let mut resp = bytes.into_response();
    if let Ok(value) = HeaderValue::from_str(&disposition) {
        resp.headers_mut()
            .insert(header::CONTENT_DISPOSITION, value);
    }
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    Ok(resp)
}

async fn handle_action(
    State(state): State<Arc<AppState>>,
    Path(action): Path<String>,
) -> Result<Redirect, (StatusCode, String)> {
    let (msg, err) = match action.as_str() {
        "start" | "stop" | "restart" => {
            let action_cn = match action.as_str() {
                "start" => "启动",
                "stop" => "停止",
                _ => "重启",
            };
            match service::service_action(&action) {
                Ok(result) => (
                    format!("{} dnsmasq: {}", action_cn, result.output),
                    !result.success,
                ),
                Err(e) => (format!("{} dnsmasq 失败: {}", action_cn, e), true),
            }
        }
        "test" => match service::test_config(&state.config_path.to_string_lossy()) {
            Ok(result) => (
                if result.success {
                    format!("配置测试通过: {}", result.output)
                } else {
                    format!("配置测试失败: {}", result.output)
                },
                !result.success,
            ),
            Err(e) => (format!("配置测试失败: {}", e), true),
        },
        _ => ("未知操作".to_string(), true),
    };

    Ok(redirect_with("/", &msg, err))
}
