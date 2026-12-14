mod config;
mod handlers;
mod html;
mod service;

use anyhow::Result;
use handlers::{router, AppState};
use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    let config_path =
        PathBuf::from(env::var("DNSMASQ_CONF").unwrap_or_else(|_| "/etc/dnsmasq.conf".to_string()));
    let backup_dir = PathBuf::from(
        env::var("DNSMASQ_BACKUP_DIR").unwrap_or_else(|_| "/etc/dnsmasq-panel/backups".to_string()),
    );
    let bind_addr = env::var("PANEL_BIND").unwrap_or_else(|_| "0.0.0.0:8080".to_string());

    let user = env::var("PANEL_USER")
        .or_else(|_| env::var("DNSMASQ_PANEL_USER"))
        .unwrap_or_else(|_| "admin".to_string());
    let pass = env::var("PANEL_PASS")
        .or_else(|_| env::var("DNSMASQ_PANEL_PASS"))
        .unwrap_or_else(|_| "admin".to_string());

    config::ensure_parent(&config_path)?;
    if !config_path.exists() {
        let default_cfg = config::DnsmasqConfig::default();
        config::write_atomic(&config_path, &config::render_config(&default_cfg))?;
    }
    std::fs::create_dir_all(&backup_dir)?;

    let state = Arc::new(AppState {
        config_path,
        backup_dir,
        user,
        pass,
    });

    let app = router(state.clone());
    let listener = TcpListener::bind(&bind_addr).await?;

    println!("dnsmasq-panel 已启动: http://{}", bind_addr);
    println!("配置文件: {}", state.config_path.display());
    println!("备份目录: {}", state.backup_dir.display());
    if state.user == "admin" && state.pass == "admin" {
        println!("警告: 正在使用默认账号 admin/admin，请通过环境变量修改密码！");
    }

    axum::serve(listener, app).await?;
    Ok(())
}
