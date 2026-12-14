use crate::config::DnsmasqConfig;
use crate::service::Lease;

const CSS: &str = r#"
:root {
  --bg: #0f172a;
  --panel: #16213e;
  --panel-2: #1b2a4a;
  --text: #e6edf7;
  --muted: #9aa8c0;
  --border: #2a3b5c;
  --accent: #4f9cf9;
  --accent-2: #2f7bd6;
  --ok: #35c07a;
  --warn: #f0b429;
  --err: #f87171;
}
* { box-sizing: border-box; }
body {
  margin: 0;
  background: linear-gradient(160deg, #0b1220 0%, #101a30 100%);
  color: var(--text);
  font: 14px/1.6 -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif;
}
a { color: var(--accent); text-decoration: none; }
a:hover { text-decoration: underline; }
.topbar {
  background: rgba(11, 18, 32, .92);
  border-bottom: 1px solid var(--border);
  padding: 14px 24px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  flex-wrap: wrap;
}
.brand { font-size: 18px; font-weight: 700; letter-spacing: .3px; }
.brand span { color: var(--accent); }
nav { display: flex; gap: 14px; flex-wrap: wrap; }
nav a { color: var(--muted); }
nav a:hover { color: var(--text); text-decoration: none; }
.wrap { max-width: 1100px; margin: 24px auto; padding: 0 20px 48px; }
h1 { font-size: 24px; margin: 0 0 6px; }
h2 { font-size: 17px; margin: 0 0 14px; color: var(--text); }
h3 { font-size: 15px; margin: 18px 0 10px; color: var(--text); }
.sub { color: var(--muted); margin-bottom: 20px; }
.card {
  background: rgba(22, 33, 62, .86);
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 18px 20px;
  margin-bottom: 18px;
  box-shadow: 0 10px 30px rgba(0,0,0,.18);
}
.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(220px, 100%), 1fr)); gap: 14px; }
.kv { display: flex; justify-content: space-between; gap: 12px; padding: 7px 0; border-bottom: 1px dashed var(--border); }
.kv:last-child { border-bottom: 0; }
.kv span:first-child { color: var(--muted); }
.badge {
  display: inline-block; padding: 3px 10px; border-radius: 999px;
  background: rgba(79,156,249,.15); color: var(--accent); border: 1px solid rgba(79,156,249,.35);
}
.badge.ok { background: rgba(53,192,122,.12); color: var(--ok); border-color: rgba(53,192,122,.35); }
.badge.warn { background: rgba(240,180,41,.12); color: var(--warn); border-color: rgba(240,180,41,.35); }
.badge.err { background: rgba(248,113,113,.12); color: var(--err); border-color: rgba(248,113,113,.35); }
.field { margin: 0 0 14px; }
.field > label { display: block; margin-bottom: 5px; color: var(--text); font-weight: 600; }
.field input[type="text"], .field input[type="number"], .field textarea, .field select {
  width: 100%; background: #0d1629; color: var(--text);
  border: 1px solid var(--border); border-radius: 8px; padding: 9px 11px;
  font: inherit; outline: none;
}
.field input:focus, .field textarea:focus, .field select:focus { border-color: var(--accent); }
.field .help { color: var(--muted); font-size: 12px; margin-top: 4px; }
.field.check { display: flex; align-items: flex-start; gap: 10px; }
.field.check label { font-weight: 500; margin: 0; display: flex; gap: 8px; align-items: center; }
.field.check input { margin-top: 4px; }
.row { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(220px, 100%), 1fr)); gap: 14px; }
textarea { resize: vertical; min-height: 92px; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace !important; }
textarea.big { min-height: 420px; }
button, .btn {
  display: inline-block; cursor: pointer; border: 0; border-radius: 8px;
  padding: 9px 16px; font: inherit; font-weight: 600;
  background: var(--accent); color: #061021;
}
button:hover, .btn:hover { background: var(--accent-2); text-decoration: none; }
button.secondary, .btn.secondary { background: #26385a; color: var(--text); }
button.danger, .btn.danger { background: #b53345; color: #fff; }
button.warnbtn, .btn.warnbtn { background: #b5821c; color: #1b1300; }
.actions { display: flex; gap: 10px; flex-wrap: wrap; align-items: center; }
.actions form { margin: 0; }
.alert { padding: 11px 14px; border-radius: 8px; margin-bottom: 16px; border: 1px solid; }
.alert.ok { background: rgba(53,192,122,.1); border-color: rgba(53,192,122,.35); color: var(--ok); }
.alert.err { background: rgba(248,113,113,.1); border-color: rgba(248,113,113,.35); color: var(--err); }
pre {
  background: #0b1324; border: 1px solid var(--border); border-radius: 8px;
  padding: 14px; overflow: auto; max-height: 620px; color: #cfe0f8;
  font: 12px/1.55 ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}
.note { color: var(--muted); font-size: 12px; }
code { background: #0d1629; padding: 1px 5px; border-radius: 4px; color: #b6d4ff; overflow-wrap: anywhere; }
hr { border: 0; border-top: 1px solid var(--border); margin: 18px 0; }
table { width: 100%; border-collapse: collapse; }
th, td { text-align: left; padding: 9px 10px; border-bottom: 1px solid var(--border); }
th { color: var(--muted); font-weight: 600; }

html { -webkit-text-size-adjust: 100%; }
img, svg { max-width: 100%; }
.kv > :first-child { flex: 0 0 auto; white-space: nowrap; }
.kv > :last-child { text-align: right; overflow-wrap: anywhere; min-width: 0; }
.kv code { display: inline-block; max-width: 100%; }
.actions .btn, .actions button { text-align: center; }
.actions.sticky {
  position: sticky; bottom: 0; z-index: 5;
  margin: 18px -20px -48px; padding: 12px 20px calc(12px + env(safe-area-inset-bottom));
  background: rgba(11, 18, 32, .94); border-top: 1px solid var(--border);
  -webkit-backdrop-filter: blur(6px); backdrop-filter: blur(6px);
}
.topbar { padding-left: max(24px, env(safe-area-inset-left)); padding-right: max(24px, env(safe-area-inset-right)); }

/* 平板及以下 */
@media (max-width: 860px) {
  .wrap { margin: 16px auto; padding: 0 14px 40px; }
  .actions.sticky { margin: 18px -14px -40px; padding-left: 14px; padding-right: 14px; }
  .card { padding: 16px 14px; border-radius: 10px; }
  h1 { font-size: 21px; }
}

/* 手机 */
@media (max-width: 640px) {
  body { font-size: 15px; }
  .topbar { padding: 10px 14px; gap: 8px; align-items: flex-start; flex-direction: column; }
  .brand { font-size: 17px; }
  nav {
    width: calc(100% + 28px); margin: 0 -14px; padding: 0 14px 2px;
    flex-wrap: nowrap; overflow-x: auto; gap: 6px; -webkit-overflow-scrolling: touch;
    scrollbar-width: none;
  }
  nav::-webkit-scrollbar { display: none; }
  nav a {
    flex: 0 0 auto; padding: 7px 13px; border-radius: 999px; white-space: nowrap;
    background: #16213e; border: 1px solid var(--border);
  }
  nav a:active { background: #1f2f55; color: var(--text); }

  /* 触控：>=16px 防止 iOS 聚焦时自动缩放，按钮/输入至少 44px 高 */
  .field input[type="text"], .field input[type="number"], .field textarea, .field select {
    font-size: 16px; min-height: 44px; padding: 10px 12px;
  }
  button, .btn { min-height: 44px; padding: 11px 16px; }
  .field.check label { min-height: 36px; }
  .field.check input { width: 20px; height: 20px; margin-top: 2px; flex: 0 0 auto; }
  textarea.big { min-height: 60vh; }
  textarea { min-height: 110px; }

  .actions { flex-direction: column; align-items: stretch; }
  .actions form { width: 100%; }
  .actions form button, .actions > .btn, .actions > button { width: 100%; }
  /* 概览页操作按钮两列排布 */
  .card > .actions { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .card > .actions form button { width: 100%; }

  pre { font-size: 11.5px; padding: 10px; max-height: 70vh; }

  /* 表格：转成卡片式堆叠，不出现横向滚动 */
  table.stack, table.stack tbody, table.stack tr, table.stack td { display: block; width: 100%; }
  table.stack thead { display: none; }
  table.stack tr {
    margin: 0 0 12px; padding: 8px 12px; background: var(--panel-2);
    border: 1px solid var(--border); border-radius: 10px;
  }
  table.stack td {
    display: flex; justify-content: space-between; gap: 14px; align-items: center;
    padding: 6px 0; border-bottom: 1px dashed var(--border); overflow-wrap: anywhere; text-align: right;
  }
  table.stack td:last-child { border-bottom: 0; }
  table.stack td::before {
    content: attr(data-label); flex: 0 0 auto; color: var(--muted); font-weight: 600; text-align: left;
  }
  table.stack td.full { display: block; text-align: left; }
  table.stack td.full::before { display: block; margin-bottom: 4px; }
  table.stack td form, table.stack td .btn, table.stack td button { width: 100%; }
}

@media (max-width: 380px) {
  .wrap { padding: 0 10px 40px; }
  .actions.sticky { margin: 18px -10px -40px; padding-left: 10px; padding-right: 10px; }
  .card { padding: 14px 12px; }
  .card > .actions { grid-template-columns: 1fr; }
}
"#;

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn checked(flag: bool) -> &'static str {
    if flag {
        " checked"
    } else {
        ""
    }
}

fn layout(title: &str, body: String) -> String {
    format!(
        r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="color-scheme" content="dark">
<meta name="theme-color" content="rgb(11,18,32)">
<title>{title} - dnsmasq 管理面板</title>
<style>{css}</style>
</head>
<body>
<header class="topbar">
  <div class="brand">dnsmasq <span>管理面板</span></div>
  <nav>
    <a href="/">概览</a>
    <a href="/config">配置</a>
    <a href="/raw">原始配置</a>
    <a href="/leases">租约</a>
    <a href="/logs">日志</a>
    <a href="/backups">备份</a>
    <a href="/download">下载配置</a>
  </nav>
</header>
<main class="wrap">
{body}
</main>
</body>
</html>"#,
        title = esc(title),
        css = CSS,
        body = body
    )
}

fn alert(msg: Option<&String>, err: bool) -> String {
    match msg {
        Some(m) if !m.is_empty() => format!(
            r#"<div class="alert {}">{}</div>"#,
            if err { "err" } else { "ok" },
            esc(m)
        ),
        _ => String::new(),
    }
}

fn text_input(name: &str, value: &str, label: &str, help: &str, typ: &str) -> String {
    format!(
        r#"<div class="field"><label for="{n}">{l}</label><input id="{n}" name="{n}" type="{t}" value="{v}"><div class="help">{h}</div></div>"#,
        n = esc(name),
        l = esc(label),
        t = esc(typ),
        v = esc(value),
        h = esc(help)
    )
}

fn textarea(name: &str, value: &str, label: &str, help: &str, rows: usize) -> String {
    format!(
        r#"<div class="field"><label for="{n}">{l}</label><textarea id="{n}" name="{n}" rows="{r}" spellcheck="false">{v}</textarea><div class="help">{h}</div></div>"#,
        n = esc(name),
        l = esc(label),
        r = rows,
        v = esc(value),
        h = esc(help)
    )
}

fn checkbox(name: &str, flag: bool, label: &str, help: &str) -> String {
    format!(
        r#"<div class="field check"><label><input type="checkbox" name="{n}"{c}> {l}</label><div class="help">{h}</div></div>"#,
        n = esc(name),
        c = checked(flag),
        l = esc(label),
        h = esc(help)
    )
}

fn section(title: &str, desc: &str, inner: String) -> String {
    format!(
        r#"<section class="card"><h2>{t}</h2><div class="note">{d}</div><hr>{inner}</section>"#,
        t = esc(title),
        d = esc(desc),
        inner = inner
    )
}

fn lines_value(v: &[String]) -> String {
    v.join("\n")
}

pub fn dashboard(
    status: &str,
    config_path: &str,
    c: &DnsmasqConfig,
    logs_preview: &str,
    msg: Option<&String>,
    err: bool,
) -> String {
    let status_class = if status.starts_with("active") || status.starts_with("running") {
        "ok"
    } else if status.starts_with("stopped") || status.starts_with("inactive") {
        "warn"
    } else {
        ""
    };

    let mut body = String::new();
    body.push_str(&alert(msg, err));
    body.push_str("<h1>概览</h1><div class=\"sub\">旁路由上的 dnsmasq 运行状态与常用操作</div>");
    body.push_str("<section class=\"card\"><h2>服务状态</h2><div class=\"grid\">");
    body.push_str(&format!(
        r#"<div><div class="kv"><span>运行状态</span><span class="badge {}">{}</span></div><div class="kv"><span>配置文件</span><code>{}</code></div><div class="kv"><span>监听端口</span><span>{}</span></div><div class="kv"><span>缓存大小</span><span>{}</span></div></div>"#,
        status_class,
        esc(status),
        esc(config_path),
        c.port.map(|v| v.to_string()).unwrap_or_else(|| "默认(53)".to_string()),
        c.cache_size.map(|v| v.to_string()).unwrap_or_else(|| "默认(150)".to_string())
    ));
    let iface_text = if c.interface.is_empty() {
        "全部".to_string()
    } else {
        c.interface.join(", ")
    };
    body.push_str(&format!(
        r#"<div><div class="kv"><span>监听接口</span><span>{}</span></div><div class="kv"><span>上游 DNS</span><span>{}</span></div><div class="kv"><span>DHCPv4 地址池</span><span>{}</span></div><div class="kv"><span>IPv6 / RA</span><span>{}</span></div></div>"#,
        esc(&iface_text),
        if c.servers.is_empty() { "默认" } else { "已配置" },
        c.dhcp_ranges.len(),
        if c.enable_ra { "已启用" } else { "未启用" }
    ));
    body.push_str("</div><hr><div class=\"actions\">");
    body.push_str("<form method=\"post\" action=\"/action/restart\"><button type=\"submit\">重启 dnsmasq</button></form>");
    body.push_str("<form method=\"post\" action=\"/action/start\"><button type=\"submit\" class=\"secondary\">启动</button></form>");
    body.push_str("<form method=\"post\" action=\"/action/stop\"><button type=\"submit\" class=\"danger\">停止</button></form>");
    body.push_str("<form method=\"post\" action=\"/action/test\"><button type=\"submit\" class=\"warnbtn\">测试配置</button></form>");
    body.push_str("</div></section>");

    body.push_str("<section class=\"card\"><h2>最近日志</h2><pre>");
    body.push_str(&esc(logs_preview));
    body.push_str("</pre><div class=\"note\"><a href=\"/logs\">查看完整日志</a></div></section>");

    layout("概览", body)
}

pub fn config_form(c: &DnsmasqConfig, msg: Option<&String>, err: bool) -> String {
    let mut body = String::new();
    body.push_str(&alert(msg, err));
    body.push_str("<h1>配置</h1><div class=\"sub\">结构化配置会生成完整 dnsmasq.conf，保存前自动测试语法。</div>");
    body.push_str("<form method=\"post\" action=\"/config\">");

    let mut s = String::new();
    s.push_str(&text_input(
        "user",
        &c.user,
        "运行用户",
        "Debian 通常为 dnsmasq",
        "text",
    ));
    s.push_str(&text_input(
        "group",
        &c.group,
        "运行用户组",
        "Debian 通常为 dnsmasq",
        "text",
    ));
    s.push_str(&text_input(
        "port",
        &c.port.map(|v| v.to_string()).unwrap_or_default(),
        "DNS 监听端口",
        "旁路由通常保持 53",
        "number",
    ));
    body.push_str(&section(
        "基本与监听",
        "决定 dnsmasq 监听哪些接口和地址。",
        s,
    ));

    let mut s = String::new();
    s.push_str(&textarea(
        "interface",
        &lines_value(&c.interface),
        "监听接口",
        "每行一个，例如 lan0、br-lan、eth1。留空表示监听所有接口。",
        4,
    ));
    s.push_str(&textarea(
        "except_interface",
        &lines_value(&c.except_interface),
        "排除接口",
        "每行一个，例如 wan0。",
        3,
    ));
    s.push_str(&textarea(
        "listen_address",
        &lines_value(&c.listen_address),
        "监听地址",
        "每行一个，例如 192.168.1.1、127.0.0.1。",
        3,
    ));
    s.push_str(&checkbox(
        "bind_interfaces",
        c.bind_interfaces,
        "bind-interfaces",
        "只绑定正在监听的接口；同机有其他 DNS 服务时建议开启。",
    ));
    s.push_str(&checkbox(
        "bind_dynamic",
        c.bind_dynamic,
        "bind-dynamic",
        "动态跟随接口变化，适合接口频繁变化的旁路由。",
    ));
    body.push_str(&section("接口绑定", "与监听接口相关的绑定策略。", s));

    let mut s = String::new();
    s.push_str(&checkbox(
        "domain_needed",
        c.domain_needed,
        "domain-needed",
        "不转发不含点号的简单主机名。",
    ));
    s.push_str(&checkbox(
        "expand_hosts",
        c.expand_hosts,
        "expand-hosts",
        "为 /etc/hosts 中的名称自动追加 domain。",
    ));
    s.push_str(&checkbox(
        "localise_queries",
        c.localise_queries,
        "localise-queries",
        "根据查询来源接口返回对应 /etc/hosts 地址。",
    ));
    s.push_str(&text_input(
        "local_ttl",
        &c.local_ttl,
        "local-ttl",
        "本地记录 TTL（秒），留空使用默认值。",
        "text",
    ));
    s.push_str(&text_input(
        "domain",
        &c.domain,
        "domain",
        "本地 DNS 域名，例如 lan。",
        "text",
    ));
    s.push_str(&text_input(
        "local_domain",
        &c.local_domain,
        "local",
        "只在本地解析的域名，例如 /lan/。",
        "text",
    ));
    s.push_str(&checkbox(
        "no_hosts",
        c.no_hosts,
        "no-hosts",
        "不读取 /etc/hosts。",
    ));
    body.push_str(&section("本机域名解析", "本地域名、主机表与查询行为。", s));

    let mut s = String::new();
    s.push_str(&checkbox(
        "no_resolv",
        c.no_resolv,
        "no-resolv",
        "不读取 /etc/resolv.conf 作为上游。",
    ));
    s.push_str(&text_input(
        "resolv_file",
        &c.resolv_file,
        "resolv-file",
        "上游 DNS 文件，通常 /etc/resolv.conf。",
        "text",
    ));
    s.push_str(&textarea(
        "servers",
        &lines_value(&c.servers),
        "上游 DNS 服务器",
        "每行一个，例如 223.5.5.5、1.1.1.1、114.114.114.114。",
        5,
    ));
    s.push_str(&text_input(
        "cache_size",
        &c.cache_size.map(|v| v.to_string()).unwrap_or_default(),
        "cache-size",
        "DNS 缓存条目数，旁路由建议 150-1000。",
        "number",
    ));
    s.push_str(&text_input(
        "neg_ttl",
        &c.neg_ttl,
        "neg-ttl",
        "强制否定缓存 TTL（秒）。",
        "text",
    ));
    s.push_str(&text_input(
        "max_cache_ttl",
        &c.max_cache_ttl,
        "max-cache-ttl",
        "缓存 TTL 上限（秒）。",
        "text",
    ));
    s.push_str(&text_input(
        "min_cache_ttl",
        &c.min_cache_ttl,
        "min-cache-ttl",
        "缓存 TTL 下限（秒）。",
        "text",
    ));
    s.push_str(&text_input(
        "dns_forward_max",
        &c.dns_forward_max,
        "dns-forward-max",
        "并发转发查询数上限。",
        "text",
    ));
    s.push_str(&checkbox(
        "stop_dns_rebind",
        c.stop_dns_rebind,
        "stop-dns-rebind",
        "丢弃私有地址应答，防 DNS rebinding。",
    ));
    s.push_str(&textarea(
        "rebind_domain",
        &lines_value(&c.rebind_domain),
        "rebind-domain-ok",
        "允许返回私有地址的域名，每行一个。",
        3,
    ));
    body.push_str(&section(
        "DNS 缓存与上游",
        "上游服务器、缓存和 DNS 安全策略。",
        s,
    ));

    let mut s = String::new();
    s.push_str(&checkbox(
        "dnssec",
        c.dnssec,
        "dnssec",
        "启用 DNSSEC 验证。",
    ));
    s.push_str(&checkbox(
        "dnssec_check_unsigned",
        c.dnssec_check_unsigned,
        "dnssec-check-unsigned",
        "要求未签名应答来自确认未签名的区域。",
    ));
    s.push_str(&checkbox(
        "proxy_dnssec",
        c.proxy_dnssec,
        "proxy-dnssec",
        "向上游传递 DNSSEC 验证结果。",
    ));
    s.push_str(&checkbox(
        "bogus_priv",
        c.bogus_priv,
        "bogus-priv",
        "把 RFC1918 私网反向查询伪造为 NXDOMAIN。",
    ));
    s.push_str(&textarea(
        "bogus_nxdomain",
        &lines_value(&c.bogus_nxdomain),
        "bogus-nxdomain",
        "把指定 IP 视为 NXDOMAIN，每行一个。",
        3,
    ));
    s.push_str(&checkbox(
        "filterwin2k",
        c.filterwin2k,
        "filterwin2k",
        "过滤 Windows 主机产生的无效 DNS 请求。",
    ));
    s.push_str(&checkbox(
        "filter_a",
        c.filter_a,
        "filter-A",
        "DNS 应答中不返回 IPv4 地址。",
    ));
    s.push_str(&checkbox(
        "filter_aaaa",
        c.filter_aaaa,
        "filter-AAAA",
        "DNS 应答中不返回 IPv6 地址。",
    ));
    s.push_str(&textarea(
        "filter_rr",
        &lines_value(&c.filter_rr),
        "filter-rr",
        "过滤指定资源记录类型，每行一个。",
        3,
    ));
    s.push_str(&checkbox(
        "strict_order",
        c.strict_order,
        "strict-order",
        "严格按 resolv.conf 顺序使用上游服务器。",
    ));
    s.push_str(&checkbox(
        "all_servers",
        c.all_servers,
        "all-servers",
        "同时向所有上游服务器发起查询。",
    ));
    s.push_str(&checkbox(
        "local_service",
        c.local_service,
        "local-service",
        "只接受直连网络的 DNS 查询。",
    ));
    s.push_str(&text_input(
        "edns_packet_max",
        &c.edns_packet_max,
        "edns-packet-max",
        "EDNS.0 最大 UDP 包大小，留空使用默认值。",
        "text",
    ));
    s.push_str(&textarea(
        "rev_server",
        &lines_value(&c.rev_server),
        "rev-server",
        "反向查询上游，每行一条，例如 192.168.2.0/24,192.168.2.1。",
        3,
    ));
    s.push_str(&text_input(
        "servers_file",
        &c.servers_file,
        "servers-file",
        "从额外文件读取 server= 指令。",
        "text",
    ));
    s.push_str(&textarea(
        "addn_hosts",
        &lines_value(&c.addn_hosts),
        "addn-hosts",
        "额外 hosts 文件，每行一个。",
        3,
    ));
    s.push_str(&textarea(
        "auth_server",
        &lines_value(&c.auth_server),
        "auth-server",
        "权威 DNS 导出，每行一条。",
        3,
    ));
    s.push_str(&textarea(
        "add_subnet",
        &lines_value(&c.add_subnet),
        "add-subnet",
        "转发 DNS 查询时附加客户端子网，每行一条。",
        3,
    ));
    body.push_str(&section(
        "OpenWrt 兼容：DNS 安全与查询策略",
        "对应 LuCI/UCI 中常见的 dnssec、boguspriv、filter_a、filter_aaaa、strictorder、allservers、localservice 等选项。",
        s,
    ));

    let mut s = String::new();
    s.push_str(&textarea(
        "address_records",
        &lines_value(&c.address_records),
        "address",
        "本地 DNS 记录，每行一条，例如 /router.lan/192.168.2.1。",
        5,
    ));
    s.push_str(&textarea(
        "cname_records",
        &lines_value(&c.cname_records),
        "cname",
        "别名记录，每行一条，例如 www.lan,nas.lan。",
        4,
    ));
    s.push_str(&textarea(
        "ipset",
        &lines_value(&c.ipset),
        "ipset",
        "把域名解析结果加入 ipset，每行一条。",
        4,
    ));
    s.push_str(&textarea(
        "nftset",
        &lines_value(&c.nftset),
        "nftset",
        "把域名解析结果加入 nftables set，每行一条。",
        4,
    ));
    body.push_str(&section(
        "DNS 记录与策略分流",
        "地址记录、CNAME 以及 ipset/nftset 分流，OpenWrt 上常由额外包实现，这里直接映射为 dnsmasq 指令。",
        s,
    ));

    let mut s = String::new();
    s.push_str(&checkbox(
        "dhcp_authoritative",
        c.dhcp_authoritative,
        "dhcp-authoritative",
        "声明本 DHCP 服务器权威，可加快客户端续租。",
    ));
    s.push_str(&textarea(
        "dhcp_ranges",
        &lines_value(&c.dhcp_ranges),
        "dhcp-range",
        "每行一个地址池，例如 192.168.2.100,192.168.2.250,255.255.255.0,12h",
        5,
    ));
    s.push_str(&textarea(
        "dhcp_options",
        &lines_value(&c.dhcp_options),
        "dhcp-option",
        "每行一个选项，例如 option:router,192.168.2.1、option:dns-server,192.168.2.1",
        5,
    ));
    s.push_str(&textarea(
        "dhcp_hosts",
        &lines_value(&c.dhcp_hosts),
        "dhcp-host",
        "静态租约，每行一个，例如 00:11:22:33:44:55,192.168.2.50,nas,24h",
        5,
    ));
    s.push_str(&textarea(
        "dhcp_ignore",
        &lines_value(&c.dhcp_ignore),
        "dhcp-ignore",
        "忽略匹配标签的客户端，每行一个。",
        3,
    ));
    s.push_str(&text_input(
        "dhcp_lease_max",
        &c.dhcp_lease_max,
        "dhcp-lease-max",
        "最大租约数量，留空则使用 dnsmasq 默认值。",
        "text",
    ));
    s.push_str(&text_input(
        "lease_file",
        &c.lease_file,
        "dhcp-leasefile",
        "租约文件位置。",
        "text",
    ));
    body.push_str(&section("DHCPv4", "IPv4 地址池、静态租约与 DHCP 选项。", s));

    let mut s = String::new();
    s.push_str(&textarea(
        "dhcp_options_force",
        &lines_value(&c.dhcp_options_force),
        "dhcp-option-force",
        "即使客户端未请求也强制下发，每行一条。",
        4,
    ));
    s.push_str(&textarea(
        "dhcp_boot",
        &lines_value(&c.dhcp_boot),
        "dhcp-boot",
        "网络启动文件，每行一条。",
        3,
    ));
    s.push_str(&checkbox(
        "read_ethers",
        c.read_ethers,
        "read-ethers",
        "从 /etc/ethers 读取静态主机信息。",
    ));
    s.push_str(&text_input(
        "dhcp_hostsfile",
        &c.dhcp_hostsfile,
        "dhcp-hostsfile",
        "从额外文件读取 DHCP 静态主机配置。",
        "text",
    ));
    s.push_str(&text_input(
        "dhcp_script",
        &c.dhcp_script,
        "dhcp-script",
        "租约创建/销毁时执行的脚本路径。",
        "text",
    ));
    s.push_str(&text_input(
        "dhcp_scriptuser",
        &c.dhcp_scriptuser,
        "dhcp-scriptuser",
        "执行租约脚本的用户。",
        "text",
    ));
    s.push_str(&checkbox(
        "script_arp",
        c.script_arp,
        "script-arp",
        "ARP 表变化时调用租约脚本。",
    ));
    s.push_str(&checkbox(
        "script_on_renewal",
        c.script_on_renewal,
        "script-on-renewal",
        "租约续期变化时也调用脚本。",
    ));
    s.push_str(&checkbox(
        "dhcp_rapid_commit",
        c.dhcp_rapid_commit,
        "dhcp-rapid-commit",
        "启用 DHCPv4 Rapid Commit。",
    ));
    s.push_str(&checkbox(
        "dhcp_fqdn",
        c.dhcp_fqdn,
        "dhcp-fqdn",
        "DHCP 客户端只使用完全限定域名。",
    ));
    s.push_str(&checkbox(
        "dhcp_ignore_clid",
        c.dhcp_ignore_clid,
        "dhcp-ignore-clid",
        "忽略客户端发送的 Client ID。",
    ));
    s.push_str(&text_input(
        "dhcp_ignore_names",
        &c.dhcp_ignore_names,
        "dhcp-ignore-names",
        "忽略 DHCP 客户端提交的主机名；可填 on 或 tag:名称。",
        "text",
    ));
    s.push_str(&checkbox(
        "add_mac",
        c.add_mac,
        "add-mac",
        "把请求方 MAC 加入转发的 DNS 查询。",
    ));
    s.push_str(&checkbox(
        "quiet_dhcp",
        c.quiet_dhcp,
        "quiet-dhcp",
        "减少 DHCPv4 常规日志；与 log-dhcp 二选一。",
    ));
    body.push_str(&section(
        "OpenWrt 兼容：DHCP 高级选项",
        "对应 LuCI/UCI 中的 dhcp_option_force、dhcp_boot、dhcpscript、rapidcommit、logdhcp 等选项。",
        s,
    ));

    let mut s = String::new();
    s.push_str(&checkbox(
        "enable_ra",
        c.enable_ra,
        "enable-ra",
        "开启 dnsmasq 的 IPv6 Router Advertisement 功能。",
    ));
    s.push_str(&textarea(
        "ipv6_ranges",
        &lines_value(&c.ipv6_ranges),
        "dhcp-range（IPv6）",
        "每行一条。SLAAC 示例：::,constructor:br-lan,slaac,64,12h；有状态示例：2001:db8:1::100,2001:db8:1::200,64,24h；无状态示例：::,constructor:br-lan,ra-stateless",
        6,
    ));
    s.push_str(&textarea(
        "ra_param",
        &lines_value(&c.ra_param),
        "ra-param",
        "每行一条，格式为 接口[,mtu:数值][,high|low],间隔[,路由生命周期]。示例：br-lan,mtu:1500,60,1800",
        4,
    ));
    s.push_str(&textarea(
        "dhcp_options6",
        &lines_value(&c.dhcp_options6),
        "DHCPv6 选项",
        "每行一条，可写 dns-server,[::] 或 option6:dns-server,[::]。[::] 表示本机 global IPv6 地址。",
        4,
    ));
    s.push_str(&textarea(
        "dhcp_hosts6",
        &lines_value(&c.dhcp_hosts6),
        "IPv6 静态租约",
        "每行一条，IPv6 地址必须用方括号，例如 00:11:22:33:44:55,[2001:db8:1::50],nas",
        4,
    ));
    s.push_str(&textarea(
        "no_dhcpv6_interface",
        &lines_value(&c.no_dhcpv6_interface),
        "no-dhcpv6-interface",
        "每行一个接口，在该接口上禁用 DHCPv6 和 RA。",
        3,
    ));
    s.push_str(&textarea(
        "dhcp_relay",
        &lines_value(&c.dhcp_relay),
        "dhcp-relay",
        "每行一条 DHCPv4/DHCPv6 中继配置。",
        3,
    ));
    s.push_str(&text_input(
        "dhcp_duid",
        &c.dhcp_duid,
        "dhcp-duid",
        "DHCPv6 DUID，格式 enterprise-id,uid。",
        "text",
    ));
    s.push_str(&checkbox(
        "quiet_ra",
        c.quiet_ra,
        "quiet-ra",
        "减少 RA 常规日志。",
    ));
    s.push_str(&checkbox(
        "quiet_dhcp6",
        c.quiet_dhcp6,
        "quiet-dhcp6",
        "减少 DHCPv6 常规日志。",
    ));
    body.push_str(&section(
        "IPv6 / RA / DHCPv6",
        "SLAAC、无状态/有状态 DHCPv6、路由通告与 RDNSS。IPv6 前缀长度不会自动推导，默认 64。",
        s,
    ));

    let mut s = String::new();
    s.push_str(&checkbox(
        "enable_tftp",
        c.enable_tftp,
        "enable-tftp",
        "启用只读 TFTP 服务。",
    ));
    s.push_str(&text_input(
        "tftp_root",
        &c.tftp_root,
        "tftp-root",
        "TFTP 根目录，例如 /srv/tftp。",
        "text",
    ));
    body.push_str(&section(
        "TFTP / 网络启动",
        "用于 PXE 无盘启动或固件分发。",
        s,
    ));

    let mut s = String::new();
    s.push_str(&checkbox(
        "log_queries",
        c.log_queries,
        "log-queries",
        "记录 DNS 查询。",
    ));
    s.push_str(&checkbox(
        "log_dhcp",
        c.log_dhcp,
        "log-dhcp",
        "记录 DHCP 交互。",
    ));
    s.push_str(&text_input(
        "log_facility",
        &c.log_facility,
        "log-facility",
        "日志文件位置，例如 /var/log/dnsmasq.log。",
        "text",
    ));
    s.push_str(&checkbox(
        "log_async",
        c.log_async,
        "log-async",
        "异步写日志，降低阻塞。",
    ));
    body.push_str(&section("日志", "调试与审计相关设置。", s));

    let mut s = String::new();
    s.push_str(&text_input(
        "conf_dir",
        &c.conf_dir,
        "conf-dir",
        "额外配置目录，例如 /etc/dnsmasq.d/,*.conf。",
        "text",
    ));
    s.push_str(&text_input(
        "pid_file",
        &c.pid_file,
        "pid-file",
        "PID 文件位置。",
        "text",
    ));
    s.push_str(&textarea(
        "extra_lines",
        &lines_value(&c.extra_lines),
        "其他任意 dnsmasq 指令",
        "每行一条，支持 address=、cname=、ptr-record=、srv-record=、txt-record=、mx-record=、ipset=、nftset= 等所有未在上表中出现的指令。注释请用 # 开头。",
        10,
    ));
    body.push_str(&section(
        "高级 / 自定义指令",
        "用于覆盖面板未结构化的全部 dnsmasq 配置项。",
        s,
    ));

    body.push_str("<div class=\"actions sticky\"><button type=\"submit\">保存配置</button><a class=\"btn secondary\" href=\"/raw\">切换到原始编辑</a></div>");
    body.push_str("</form>");

    layout("配置", body)
}

pub fn raw_form(path: &str, content: &str, msg: Option<&String>, err: bool) -> String {
    let mut body = String::new();
    body.push_str(&alert(msg, err));
    body.push_str(&format!(
        "<h1>原始配置</h1><div class=\"sub\">直接编辑 <code>{}</code>。保存前会执行 dnsmasq --test。</div>",
        esc(path)
    ));
    body.push_str("<form method=\"post\" action=\"/raw\">");
    body.push_str(&format!(
        r#"<div class="field"><label for="content">配置内容</label><textarea id="content" name="content" class="big" spellcheck="false">{}</textarea><div class="help">任意 dnsmasq.conf 合法指令均可写在这里。</div></div>"#,
        esc(content)
    ));
    body.push_str("<div class=\"actions sticky\"><button type=\"submit\">保存并测试</button><a class=\"btn secondary\" href=\"/config\">返回结构化配置</a></div>");
    body.push_str("</form>");
    layout("原始配置", body)
}

pub fn leases_page(
    lease_file: &str,
    leases: &[Lease],
    static_v4: &[String],
    static_v6: &[String],
    msg: Option<&String>,
    err: bool,
) -> String {
    let mut body = String::new();
    body.push_str(&alert(msg, err));
    body.push_str("<h1>租约</h1>");
    body.push_str(&format!(
        "<div class=\"sub\">当前 DHCP 租约文件：<code>{}</code></div>",
        esc(lease_file)
    ));

    body.push_str("<section class=\"card\"><h2>活动 DHCP 租约</h2>");
    if leases.is_empty() {
        body.push_str("<p class=\"note\">暂无活动租约，或租约文件不存在。</p>");
    } else {
        body.push_str("<table class=\"stack\"><thead><tr><th>到期时间</th><th>MAC</th><th>IP</th><th>主机名</th><th>客户端标识</th></tr></thead><tbody>");
        for l in leases {
            body.push_str(&format!(
                "<tr><td data-label=\"到期时间\">{}</td><td data-label=\"MAC\"><code>{}</code></td><td data-label=\"IP\"><code>{}</code></td><td data-label=\"主机名\">{}</td><td data-label=\"客户端标识\">{}</td></tr>",
                esc(&l.expires_at),
                esc(&l.mac),
                esc(&l.ip),
                esc(&l.hostname),
                esc(&l.client)
            ));
        }
        body.push_str("</tbody></table>");
    }
    body.push_str("</section>");

    let render_static = |title: &str, family: &str, entries: &[String]| -> String {
        let mut s = format!("<section class=\"card\"><h2>{}</h2>", esc(title));
        if entries.is_empty() {
            s.push_str("<p class=\"note\">暂无静态租约。</p>");
        } else {
            s.push_str("<table class=\"stack\"><thead><tr><th>配置</th><th>操作</th></tr></thead><tbody>");
            for (i, entry) in entries.iter().enumerate() {
                s.push_str(&format!(
                    r#"<tr><td class="full" data-label="配置"><code>{}</code></td><td data-label="操作"><form method="post" action="/leases/static/delete"><input type="hidden" name="family" value="{}"><input type="hidden" name="index" value="{}"><button type="submit" class="danger" onclick="return confirm('确定删除这条静态租约？')">删除</button></form></td></tr>"#,
                    esc(entry),
                    esc(family),
                    i
                ));
            }
            s.push_str("</tbody></table>");
        }
        s.push_str("</section>");
        s
    };

    body.push_str(&render_static("静态租约（IPv4）", "v4", static_v4));
    body.push_str(&render_static("静态租约（IPv6）", "v6", static_v6));

    body.push_str("<section class=\"card\"><h2>新增静态租约</h2>");
    body.push_str("<form method=\"post\" action=\"/leases/static/add\">");
    body.push_str(&textarea(
        "entry",
        "",
        "dhcp-host 配置",
        "示例：00:11:22:33:44:55,192.168.2.50,nas,24h；IPv6 示例：00:11:22:33:44:55,[2001:db8:1::50],nas",
        4,
    ));
    body.push_str("<div class=\"field\"><label for=\"family\">类型</label><select id=\"family\" name=\"family\"><option value=\"auto\">自动识别</option><option value=\"v4\">IPv4</option><option value=\"v6\">IPv6</option></select></div>");
    body.push_str("<div class=\"actions\"><button type=\"submit\">添加静态租约</button></div>");
    body.push_str("</form></section>");

    layout("租约", body)
}

pub fn logs_page(logs: &str, msg: Option<&String>, err: bool) -> String {
    let mut body = String::new();
    body.push_str(&alert(msg, err));
    body.push_str("<h1>日志</h1><div class=\"sub\">最近 200 条 dnsmasq 服务日志。</div>");
    body.push_str("<section class=\"card\"><pre>");
    body.push_str(&esc(logs));
    body.push_str("</pre></section>");
    body.push_str("<div class=\"actions\"><form method=\"post\" action=\"/action/restart\"><button type=\"submit\" class=\"danger\">重启服务</button></form></div>");
    layout("日志", body)
}

pub fn backups_page(files: &[String], msg: Option<&String>, err: bool) -> String {
    let mut body = String::new();
    body.push_str(&alert(msg, err));
    body.push_str("<h1>备份</h1><div class=\"sub\">每次保存配置都会自动生成一份备份。</div>");
    body.push_str("<section class=\"card\">");
    if files.is_empty() {
        body.push_str("<p class=\"note\">暂无备份。</p>");
    } else {
        body.push_str("<table class=\"stack\"><thead><tr><th>文件名</th><th>操作</th></tr></thead><tbody>");
        for f in files {
            let safe = esc(f);
            body.push_str(&format!(
                r#"<tr><td class="full" data-label="文件名"><code>{}</code></td><td data-label="操作"><a class="btn secondary" href="/backup/{}">下载</a></td></tr>"#,
                safe,
                urlencode_path(f)
            ));
        }
        body.push_str("</tbody></table>");
    }
    body.push_str("</section>");
    layout("备份", body)
}

fn urlencode_path(s: &str) -> String {
    urlencoding::encode(s).to_string()
}
