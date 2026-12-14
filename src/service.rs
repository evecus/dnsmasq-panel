use anyhow::{Context, Result};
use chrono::Local;
use std::fs;
use std::process::{Command, Output};

#[derive(Debug, Clone)]
pub struct CmdResult {
    pub success: bool,
    pub output: String,
}

fn output_text(out: &Output) -> String {
    let mut s = String::new();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    if !stdout.trim().is_empty() {
        s.push_str(stdout.trim());
    }
    if !stderr.trim().is_empty() {
        if !s.is_empty() {
            s.push('\n');
        }
        s.push_str(stderr.trim());
    }
    if s.is_empty() {
        s.push_str("命令执行完成，无输出");
    }
    s
}

fn wrap(out: Output) -> CmdResult {
    CmdResult {
        success: out.status.success(),
        output: output_text(&out),
    }
}

fn no_systemd(out: &Output) -> bool {
    let s = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    s.contains("System has not been booted with systemd")
        || s.contains("Failed to connect to bus")
        || s.contains("No such file or directory")
        || s.contains("command not found")
}

/// 使用 dnsmasq --test 校验配置文件语法。
pub fn test_config(config_path: &str) -> Result<CmdResult> {
    let out = Command::new("dnsmasq")
        .arg("--test")
        .arg(format!("--conf-file={}", config_path))
        .output()
        .context("无法执行 dnsmasq，请确认已安装 dnsmasq")?;
    Ok(wrap(out))
}

/// 执行 systemctl 动作；非 systemd 环境自动回退到 SysV init 脚本。
pub fn service_action(action: &str) -> Result<CmdResult> {
    match Command::new("systemctl")
        .arg(action)
        .arg("dnsmasq")
        .output()
    {
        Ok(out) if !no_systemd(&out) => return Ok(wrap(out)),
        _ => {}
    }

    if let Ok(out) = Command::new("/etc/init.d/dnsmasq").arg(action).output() {
        return Ok(wrap(out));
    }

    let out = Command::new("service")
        .arg("dnsmasq")
        .arg(action)
        .output()
        .context("无法执行 systemctl / init.d / service 来管理服务")?;
    Ok(wrap(out))
}

fn process_running(name: &str) -> bool {
    let Ok(entries) = fs::read_dir("/proc") else {
        return false;
    };
    for entry in entries.flatten() {
        let comm = entry.path().join("comm");
        if let Ok(s) = fs::read_to_string(comm) {
            if s.trim() == name {
                return true;
            }
        }
    }
    false
}

/// 获取服务状态。优先 systemctl，非 systemd 环境回退到 /proc 进程检测。
pub fn service_status() -> String {
    if let Ok(out) = Command::new("systemctl")
        .arg("is-active")
        .arg("dnsmasq")
        .output()
    {
        if !no_systemd(&out) {
            let state = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !state.is_empty() {
                return format!("{} (systemd)", state);
            }
        }
    }

    if process_running("dnsmasq") {
        "running (process)".to_string()
    } else {
        "stopped".to_string()
    }
}

#[derive(Debug, Clone)]
pub struct Lease {
    pub expires_at: String,
    pub mac: String,
    pub ip: String,
    pub hostname: String,
    pub client: String,
}

/// 读取 dnsmasq 当前 DHCP 租约文件。
pub fn dhcp_leases(path: &str) -> Result<Vec<Lease>> {
    let text = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e).with_context(|| format!("读取租约文件失败: {}", path)),
    };

    let mut leases = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 4 {
            continue;
        }
        let expires_at = parts[0]
            .parse::<i64>()
            .ok()
            .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0))
            .map(|dt| {
                dt.with_timezone(&Local)
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string()
            })
            .unwrap_or_else(|| parts[0].to_string());
        leases.push(Lease {
            expires_at,
            mac: parts[1].to_string(),
            ip: parts[2].to_string(),
            hostname: if parts[3] == "*" {
                String::new()
            } else {
                parts[3].to_string()
            },
            client: parts.get(4).unwrap_or(&"").to_string(),
        });
    }
    Ok(leases)
}

/// 读取最近日志。优先 journalctl，其次 /var/log/dnsmasq.log，最后 /var/log/syslog。
pub fn recent_logs() -> String {
    if let Ok(out) = Command::new("journalctl")
        .arg("-u")
        .arg("dnsmasq")
        .arg("-n")
        .arg("200")
        .arg("--no-pager")
        .output()
    {
        if out.status.success() {
            let text = output_text(&out);
            if !text.is_empty() && !text.contains("No journal files were found") {
                return text;
            }
        }
    }

    for path in ["/var/log/dnsmasq.log", "/var/log/syslog"] {
        if let Ok(out) = Command::new("tail").arg("-n").arg("300").arg(path).output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                let filtered: Vec<&str> = if path.contains("syslog") {
                    text.lines()
                        .filter(|l| l.to_lowercase().contains("dnsmasq"))
                        .collect()
                } else {
                    text.lines().collect()
                };
                if !filtered.is_empty() {
                    let take = filtered.len().min(200);
                    return filtered[filtered.len() - take..].join("\n");
                }
            }
        }
    }

    "没有找到可用日志。请确认 journalctl、/var/log/dnsmasq.log 或 /var/log/syslog 可读。"
        .to_string()
}
