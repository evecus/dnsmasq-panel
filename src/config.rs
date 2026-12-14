use anyhow::{Context, Result};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// dnsmasq 配置的结构化表示。
///
/// 说明：dnsmasq 的指令非常多，面板覆盖旁路由场景下的常用/核心指令；
/// 其他任意指令（address/cname/srv-record/txt-record/ipset 等）可通过
/// `extra_lines` 原样保留，从而不丢失任何配置能力。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsmasqConfig {
    pub user: String,
    pub group: String,
    pub port: Option<u16>,

    pub interface: Vec<String>,
    pub except_interface: Vec<String>,
    pub listen_address: Vec<String>,
    pub bind_interfaces: bool,
    pub bind_dynamic: bool,

    pub domain_needed: bool,
    pub expand_hosts: bool,
    pub localise_queries: bool,
    pub local_ttl: String,

    pub domain: String,
    pub local_domain: String,
    pub no_hosts: bool,

    pub no_resolv: bool,
    pub resolv_file: String,
    pub servers: Vec<String>,

    pub cache_size: Option<u32>,
    pub neg_ttl: String,
    pub max_cache_ttl: String,
    pub min_cache_ttl: String,
    pub dns_forward_max: String,
    pub stop_dns_rebind: bool,
    pub rebind_domain: Vec<String>,

    pub dnssec: bool,
    pub dnssec_check_unsigned: bool,
    pub proxy_dnssec: bool,
    pub bogus_priv: bool,
    pub bogus_nxdomain: Vec<String>,
    pub filterwin2k: bool,
    pub filter_a: bool,
    pub filter_aaaa: bool,
    pub filter_rr: Vec<String>,
    pub strict_order: bool,
    pub all_servers: bool,
    pub local_service: bool,
    pub edns_packet_max: String,
    pub rev_server: Vec<String>,
    pub servers_file: String,
    pub addn_hosts: Vec<String>,
    pub address_records: Vec<String>,
    pub cname_records: Vec<String>,
    pub ipset: Vec<String>,
    pub nftset: Vec<String>,
    pub auth_server: Vec<String>,
    pub add_subnet: Vec<String>,

    pub dhcp_authoritative: bool,
    pub dhcp_ranges: Vec<String>,
    pub dhcp_options: Vec<String>,
    pub dhcp_hosts: Vec<String>,
    pub dhcp_ignore: Vec<String>,
    pub dhcp_lease_max: String,
    pub lease_file: String,
    pub dhcp_options_force: Vec<String>,
    pub dhcp_boot: Vec<String>,
    pub read_ethers: bool,
    pub dhcp_hostsfile: String,
    pub dhcp_script: String,
    pub dhcp_scriptuser: String,
    pub script_arp: bool,
    pub script_on_renewal: bool,
    pub dhcp_rapid_commit: bool,
    pub dhcp_fqdn: bool,
    pub dhcp_ignore_clid: bool,
    pub dhcp_ignore_names: String,
    pub add_mac: bool,
    pub quiet_dhcp: bool,

    pub enable_ra: bool,
    pub ipv6_ranges: Vec<String>,
    pub ra_param: Vec<String>,
    pub dhcp_options6: Vec<String>,
    pub dhcp_hosts6: Vec<String>,
    pub no_dhcpv6_interface: Vec<String>,
    pub dhcp_relay: Vec<String>,
    pub dhcp_duid: String,
    pub quiet_ra: bool,
    pub quiet_dhcp6: bool,

    pub enable_tftp: bool,
    pub tftp_root: String,

    pub log_queries: bool,
    pub log_dhcp: bool,
    pub log_facility: String,
    pub log_async: bool,

    pub conf_dir: String,
    pub pid_file: String,

    /// 未被结构化面板识别的指令、注释、DNS 记录等，原样写入配置文件末尾。
    pub extra_lines: Vec<String>,
}

impl DnsmasqConfig {
    /// 解析/保存已有配置时使用的“空白”基线：不注入任何默认值，
    /// 文件里没写的指令保存后也不会凭空出现。
    pub fn blank() -> Self {
        Self {
            user: String::new(),
            group: String::new(),
            port: None,
            resolv_file: String::new(),
            cache_size: None,
            lease_file: String::new(),
            log_facility: String::new(),
            log_async: false,
            conf_dir: String::new(),
            pid_file: String::new(),
            ..Self::default()
        }
    }
}

impl Default for DnsmasqConfig {
    fn default() -> Self {
        Self {
            user: "dnsmasq".to_string(),
            group: "dnsmasq".to_string(),
            port: Some(53),
            interface: vec![],
            except_interface: vec![],
            listen_address: vec![],
            bind_interfaces: false,
            bind_dynamic: false,
            domain_needed: false,
            expand_hosts: false,
            localise_queries: false,
            local_ttl: String::new(),
            domain: String::new(),
            local_domain: String::new(),
            no_hosts: false,
            no_resolv: false,
            resolv_file: "/etc/resolv.conf".to_string(),
            servers: vec![],
            cache_size: Some(150),
            neg_ttl: String::new(),
            max_cache_ttl: String::new(),
            min_cache_ttl: String::new(),
            dns_forward_max: String::new(),
            stop_dns_rebind: false,
            rebind_domain: vec![],
            dnssec: false,
            dnssec_check_unsigned: false,
            proxy_dnssec: false,
            bogus_priv: false,
            bogus_nxdomain: vec![],
            filterwin2k: false,
            filter_a: false,
            filter_aaaa: false,
            filter_rr: vec![],
            strict_order: false,
            all_servers: false,
            local_service: false,
            edns_packet_max: String::new(),
            rev_server: vec![],
            servers_file: String::new(),
            addn_hosts: vec![],
            address_records: vec![],
            cname_records: vec![],
            ipset: vec![],
            nftset: vec![],
            auth_server: vec![],
            add_subnet: vec![],
            dhcp_authoritative: false,
            dhcp_ranges: vec![],
            dhcp_options: vec![],
            dhcp_hosts: vec![],
            dhcp_ignore: vec![],
            dhcp_lease_max: String::new(),
            lease_file: "/var/lib/misc/dnsmasq.leases".to_string(),
            dhcp_options_force: vec![],
            dhcp_boot: vec![],
            read_ethers: false,
            dhcp_hostsfile: String::new(),
            dhcp_script: String::new(),
            dhcp_scriptuser: String::new(),
            script_arp: false,
            script_on_renewal: false,
            dhcp_rapid_commit: false,
            dhcp_fqdn: false,
            dhcp_ignore_clid: false,
            dhcp_ignore_names: String::new(),
            add_mac: false,
            quiet_dhcp: false,
            enable_ra: false,
            ipv6_ranges: vec![],
            ra_param: vec![],
            dhcp_options6: vec![],
            dhcp_hosts6: vec![],
            no_dhcpv6_interface: vec![],
            dhcp_relay: vec![],
            dhcp_duid: String::new(),
            quiet_ra: false,
            quiet_dhcp6: false,
            enable_tftp: false,
            tftp_root: String::new(),
            log_queries: false,
            log_dhcp: false,
            log_facility: "/var/log/dnsmasq.log".to_string(),
            log_async: true,
            conf_dir: "/etc/dnsmasq.d/,*.conf".to_string(),
            pid_file: "/run/dnsmasq/dnsmasq.pid".to_string(),
            extra_lines: vec![],
        }
    }
}

/// 表单数据结构。所有字段都是字符串或 Option<String>，便于 axum 的 Form 提取。
#[derive(Debug, Deserialize, Default)]
pub struct ConfigForm {
    pub user: Option<String>,
    pub group: Option<String>,
    pub port: Option<String>,

    pub interface: Option<String>,
    pub except_interface: Option<String>,
    pub listen_address: Option<String>,
    pub bind_interfaces: Option<String>,
    pub bind_dynamic: Option<String>,

    pub domain_needed: Option<String>,
    pub expand_hosts: Option<String>,
    pub localise_queries: Option<String>,
    pub local_ttl: Option<String>,

    pub domain: Option<String>,
    pub local_domain: Option<String>,
    pub no_hosts: Option<String>,

    pub no_resolv: Option<String>,
    pub resolv_file: Option<String>,
    pub servers: Option<String>,

    pub cache_size: Option<String>,
    pub neg_ttl: Option<String>,
    pub max_cache_ttl: Option<String>,
    pub min_cache_ttl: Option<String>,
    pub dns_forward_max: Option<String>,
    pub stop_dns_rebind: Option<String>,
    pub rebind_domain: Option<String>,

    pub dnssec: Option<String>,
    pub dnssec_check_unsigned: Option<String>,
    pub proxy_dnssec: Option<String>,
    pub bogus_priv: Option<String>,
    pub bogus_nxdomain: Option<String>,
    pub filterwin2k: Option<String>,
    pub filter_a: Option<String>,
    pub filter_aaaa: Option<String>,
    pub filter_rr: Option<String>,
    pub strict_order: Option<String>,
    pub all_servers: Option<String>,
    pub local_service: Option<String>,
    pub edns_packet_max: Option<String>,
    pub rev_server: Option<String>,
    pub servers_file: Option<String>,
    pub addn_hosts: Option<String>,
    pub address_records: Option<String>,
    pub cname_records: Option<String>,
    pub ipset: Option<String>,
    pub nftset: Option<String>,
    pub auth_server: Option<String>,
    pub add_subnet: Option<String>,

    pub dhcp_authoritative: Option<String>,
    pub dhcp_ranges: Option<String>,
    pub dhcp_options: Option<String>,
    pub dhcp_hosts: Option<String>,
    pub dhcp_ignore: Option<String>,
    pub dhcp_lease_max: Option<String>,
    pub lease_file: Option<String>,
    pub dhcp_options_force: Option<String>,
    pub dhcp_boot: Option<String>,
    pub read_ethers: Option<String>,
    pub dhcp_hostsfile: Option<String>,
    pub dhcp_script: Option<String>,
    pub dhcp_scriptuser: Option<String>,
    pub script_arp: Option<String>,
    pub script_on_renewal: Option<String>,
    pub dhcp_rapid_commit: Option<String>,
    pub dhcp_fqdn: Option<String>,
    pub dhcp_ignore_clid: Option<String>,
    pub dhcp_ignore_names: Option<String>,
    pub add_mac: Option<String>,
    pub quiet_dhcp: Option<String>,

    pub enable_ra: Option<String>,
    pub ipv6_ranges: Option<String>,
    pub ra_param: Option<String>,
    pub dhcp_options6: Option<String>,
    pub dhcp_hosts6: Option<String>,
    pub no_dhcpv6_interface: Option<String>,
    pub dhcp_relay: Option<String>,
    pub dhcp_duid: Option<String>,
    pub quiet_ra: Option<String>,
    pub quiet_dhcp6: Option<String>,

    pub enable_tftp: Option<String>,
    pub tftp_root: Option<String>,

    pub log_queries: Option<String>,
    pub log_dhcp: Option<String>,
    pub log_facility: Option<String>,
    pub log_async: Option<String>,

    pub conf_dir: Option<String>,
    pub pid_file: Option<String>,
    pub extra_lines: Option<String>,
}

fn is_on(v: &Option<String>) -> bool {
    matches!(v, Some(s) if s == "on" || s == "true" || s == "1" || s == "yes")
}

/// 把 textarea 内容拆成配置项行；忽略空行与以 # 开头的说明行。
fn values(v: &Option<String>) -> Vec<String> {
    v.as_deref()
        .unwrap_or("")
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .collect()
}

/// 高级指令区域保留注释与空行以外的所有内容。
fn extra_values(v: &Option<String>) -> Vec<String> {
    v.as_deref()
        .unwrap_or("")
        .lines()
        .map(|s| s.trim_end().to_string())
        .filter(|s| !s.trim().is_empty())
        .collect()
}

impl From<ConfigForm> for DnsmasqConfig {
    fn from(f: ConfigForm) -> Self {
        let mut c = DnsmasqConfig::blank();

        c.user = f.user.unwrap_or_default();
        c.group = f.group.unwrap_or_default();
        c.port = f.port.and_then(|s| s.trim().parse().ok());

        c.interface = values(&f.interface);
        c.except_interface = values(&f.except_interface);
        c.listen_address = values(&f.listen_address);
        c.bind_interfaces = is_on(&f.bind_interfaces);
        c.bind_dynamic = is_on(&f.bind_dynamic);

        c.domain_needed = is_on(&f.domain_needed);
        c.expand_hosts = is_on(&f.expand_hosts);
        c.localise_queries = is_on(&f.localise_queries);
        c.local_ttl = f.local_ttl.unwrap_or_default();

        c.domain = f.domain.unwrap_or_default();
        c.local_domain = f.local_domain.unwrap_or_default();
        c.no_hosts = is_on(&f.no_hosts);

        c.no_resolv = is_on(&f.no_resolv);
        c.resolv_file = f.resolv_file.unwrap_or_default();
        c.servers = values(&f.servers);

        c.cache_size = f.cache_size.and_then(|s| s.trim().parse().ok());
        c.neg_ttl = f.neg_ttl.unwrap_or_default();
        c.max_cache_ttl = f.max_cache_ttl.unwrap_or_default();
        c.min_cache_ttl = f.min_cache_ttl.unwrap_or_default();
        c.dns_forward_max = f.dns_forward_max.unwrap_or_default();
        c.stop_dns_rebind = is_on(&f.stop_dns_rebind);
        c.rebind_domain = values(&f.rebind_domain);

        c.dnssec = is_on(&f.dnssec);
        c.dnssec_check_unsigned = is_on(&f.dnssec_check_unsigned);
        c.proxy_dnssec = is_on(&f.proxy_dnssec);
        c.bogus_priv = is_on(&f.bogus_priv);
        c.bogus_nxdomain = values(&f.bogus_nxdomain);
        c.filterwin2k = is_on(&f.filterwin2k);
        c.filter_a = is_on(&f.filter_a);
        c.filter_aaaa = is_on(&f.filter_aaaa);
        c.filter_rr = values(&f.filter_rr);
        c.strict_order = is_on(&f.strict_order);
        c.all_servers = is_on(&f.all_servers);
        c.local_service = is_on(&f.local_service);
        c.edns_packet_max = f.edns_packet_max.unwrap_or_default();
        c.rev_server = values(&f.rev_server);
        c.servers_file = f.servers_file.unwrap_or_default();
        c.addn_hosts = values(&f.addn_hosts);
        c.address_records = values(&f.address_records);
        c.cname_records = values(&f.cname_records);
        c.ipset = values(&f.ipset);
        c.nftset = values(&f.nftset);
        c.auth_server = values(&f.auth_server);
        c.add_subnet = values(&f.add_subnet);

        c.dhcp_authoritative = is_on(&f.dhcp_authoritative);
        c.dhcp_ranges = values(&f.dhcp_ranges);
        c.dhcp_options = values(&f.dhcp_options);
        c.dhcp_hosts = values(&f.dhcp_hosts);
        c.dhcp_ignore = values(&f.dhcp_ignore);
        c.dhcp_lease_max = f.dhcp_lease_max.unwrap_or_default();
        c.lease_file = f.lease_file.unwrap_or_default();
        c.dhcp_options_force = values(&f.dhcp_options_force);
        c.dhcp_boot = values(&f.dhcp_boot);
        c.read_ethers = is_on(&f.read_ethers);
        c.dhcp_hostsfile = f.dhcp_hostsfile.unwrap_or_default();
        c.dhcp_script = f.dhcp_script.unwrap_or_default();
        c.dhcp_scriptuser = f.dhcp_scriptuser.unwrap_or_default();
        c.script_arp = is_on(&f.script_arp);
        c.script_on_renewal = is_on(&f.script_on_renewal);
        c.dhcp_rapid_commit = is_on(&f.dhcp_rapid_commit);
        c.dhcp_fqdn = is_on(&f.dhcp_fqdn);
        c.dhcp_ignore_clid = is_on(&f.dhcp_ignore_clid);
        c.dhcp_ignore_names = f.dhcp_ignore_names.unwrap_or_default();
        c.add_mac = is_on(&f.add_mac);
        c.quiet_dhcp = is_on(&f.quiet_dhcp);

        c.enable_ra = is_on(&f.enable_ra);
        c.ipv6_ranges = values(&f.ipv6_ranges);
        c.ra_param = values(&f.ra_param);
        c.dhcp_options6 = values(&f.dhcp_options6);
        c.dhcp_hosts6 = values(&f.dhcp_hosts6);
        c.no_dhcpv6_interface = values(&f.no_dhcpv6_interface);
        c.dhcp_relay = values(&f.dhcp_relay);
        c.dhcp_duid = f.dhcp_duid.unwrap_or_default();
        c.quiet_ra = is_on(&f.quiet_ra);
        c.quiet_dhcp6 = is_on(&f.quiet_dhcp6);

        c.enable_tftp = is_on(&f.enable_tftp);
        c.tftp_root = f.tftp_root.unwrap_or_default();

        c.log_queries = is_on(&f.log_queries);
        c.log_dhcp = is_on(&f.log_dhcp);
        c.log_facility = f.log_facility.unwrap_or_default();
        c.log_async = is_on(&f.log_async);

        c.conf_dir = f.conf_dir.unwrap_or_default();
        c.pid_file = f.pid_file.unwrap_or_default();
        c.extra_lines = extra_values(&f.extra_lines);

        c
    }
}

/// 粗略判断 dhcp-range 是否为 IPv6：IPv6 地址通常包含多个冒号，
/// 而 IPv4 的 net:/tag: 前缀只有一个冒号。
fn is_ipv6_range(value: &str) -> bool {
    value.matches(':').count() >= 2
}

/// dnsmasq 中 IPv6 静态租约地址需要用方括号包裹。
pub fn is_ipv6_host(value: &str) -> bool {
    // dnsmasq 要求 DHCPv6 地址用方括号包裹；MAC 地址本身也含冒号，不能按冒号数判断。
    value.contains('[')
}

/// 允许用户在表单里写 `dns-server,[::]` 或 `option6:dns-server,[::]`。
fn normalize_option6(value: &str) -> String {
    let v = value.trim();
    if v.starts_with("option6:") {
        v.to_string()
    } else {
        format!("option6:{}", v)
    }
}

fn push_val(out: &mut Vec<String>, key: &str, value: &str) {
    if !value.trim().is_empty() {
        out.push(format!("{}={}", key, value.trim()));
    }
}

/// 用于可由开关或带标签值组成的指令，例如 dhcp-ignore-names。
fn push_flag_or_val(out: &mut Vec<String>, key: &str, value: &str) {
    let v = value.trim();
    if v.is_empty() {
        return;
    }
    if v == "on" || v == "true" || v == "1" || v == "yes" {
        out.push(key.to_string());
    } else {
        push_val(out, key, v);
    }
}

fn split_directive(line: &str) -> Option<(&str, &str)> {
    let t = line.trim();
    if t.is_empty() || t.starts_with('#') {
        return None;
    }
    if let Some((k, v)) = t.split_once('=') {
        Some((k.trim(), v.trim()))
    } else {
        Some((t, ""))
    }
}

/// 从已有 dnsmasq.conf 解析出结构化配置；未识别的行保留到 extra_lines。
pub fn parse_config(text: &str) -> DnsmasqConfig {
    let mut c = DnsmasqConfig::blank();

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((key, val)) = split_directive(line) else {
            c.extra_lines.push(line.to_string());
            continue;
        };

        match key {
            "user" => c.user = val.to_string(),
            "group" => c.group = val.to_string(),
            "port" => {
                if let Ok(v) = val.parse() {
                    c.port = Some(v);
                }
            }
            "interface" => c.interface.push(val.to_string()),
            "except-interface" => c.except_interface.push(val.to_string()),
            "listen-address" => c.listen_address.push(val.to_string()),
            "bind-interfaces" => c.bind_interfaces = true,
            "bind-dynamic" => c.bind_dynamic = true,

            "domain-needed" => c.domain_needed = true,
            "expand-hosts" => c.expand_hosts = true,
            "localise-queries" => c.localise_queries = true,
            "local-ttl" => c.local_ttl = val.to_string(),

            "domain" => c.domain = val.to_string(),
            "local" => c.local_domain = val.to_string(),
            "no-hosts" => c.no_hosts = true,

            "no-resolv" => c.no_resolv = true,
            "resolv-file" => c.resolv_file = val.to_string(),
            "server" => c.servers.push(val.to_string()),

            "cache-size" => {
                if let Ok(v) = val.parse() {
                    c.cache_size = Some(v);
                }
            }
            "neg-ttl" => c.neg_ttl = val.to_string(),
            "max-cache-ttl" => c.max_cache_ttl = val.to_string(),
            "min-cache-ttl" => c.min_cache_ttl = val.to_string(),
            "dns-forward-max" => c.dns_forward_max = val.to_string(),
            "stop-dns-rebind" => c.stop_dns_rebind = true,
            "rebind-domain-ok" => c.rebind_domain.push(val.to_string()),

            "dnssec" => c.dnssec = true,
            "dnssec-check-unsigned" => c.dnssec_check_unsigned = true,
            "proxy-dnssec" => c.proxy_dnssec = true,
            "bogus-priv" => c.bogus_priv = true,
            "bogus-nxdomain" => c.bogus_nxdomain.push(val.to_string()),
            "filterwin2k" => c.filterwin2k = true,
            "filter-A" => c.filter_a = true,
            "filter-AAAA" => c.filter_aaaa = true,
            "filter-rr" => c.filter_rr.push(val.to_string()),
            "strict-order" => c.strict_order = true,
            "all-servers" => c.all_servers = true,
            "local-service" => c.local_service = true,
            "edns-packet-max" => c.edns_packet_max = val.to_string(),
            "rev-server" => c.rev_server.push(val.to_string()),
            "servers-file" => c.servers_file = val.to_string(),
            "addn-hosts" => c.addn_hosts.push(val.to_string()),
            "address" => c.address_records.push(val.to_string()),
            "cname" => c.cname_records.push(val.to_string()),
            "ipset" => c.ipset.push(val.to_string()),
            "nftset" => c.nftset.push(val.to_string()),
            "auth-server" => c.auth_server.push(val.to_string()),
            "add-subnet" => c.add_subnet.push(val.to_string()),

            "dhcp-authoritative" => c.dhcp_authoritative = true,
            "dhcp-range" => {
                if is_ipv6_range(val) {
                    c.ipv6_ranges.push(val.to_string());
                } else {
                    c.dhcp_ranges.push(val.to_string());
                }
            }
            "dhcp-option" => {
                if val.starts_with("option6:") {
                    c.dhcp_options6.push(val.to_string());
                } else {
                    c.dhcp_options.push(val.to_string());
                }
            }
            "dhcp-host" => {
                if is_ipv6_host(val) {
                    c.dhcp_hosts6.push(val.to_string());
                } else {
                    c.dhcp_hosts.push(val.to_string());
                }
            }
            "dhcp-ignore" => c.dhcp_ignore.push(val.to_string()),
            "dhcp-lease-max" => c.dhcp_lease_max = val.to_string(),
            "dhcp-leasefile" => c.lease_file = val.to_string(),
            "dhcp-option-force" => c.dhcp_options_force.push(val.to_string()),
            "dhcp-boot" => c.dhcp_boot.push(val.to_string()),
            "read-ethers" => c.read_ethers = true,
            "dhcp-hostsfile" => c.dhcp_hostsfile = val.to_string(),
            "dhcp-script" => c.dhcp_script = val.to_string(),
            "dhcp-scriptuser" => c.dhcp_scriptuser = val.to_string(),
            "script-arp" => c.script_arp = true,
            "script-on-renewal" => c.script_on_renewal = true,
            "dhcp-rapid-commit" => c.dhcp_rapid_commit = true,
            "dhcp-fqdn" => c.dhcp_fqdn = true,
            "dhcp-ignore-clid" => c.dhcp_ignore_clid = true,
            "dhcp-ignore-names" => {
                c.dhcp_ignore_names = if val.is_empty() {
                    "on".to_string()
                } else {
                    val.to_string()
                }
            }
            "add-mac" => c.add_mac = true,
            "quiet-dhcp" => c.quiet_dhcp = true,

            "enable-ra" => c.enable_ra = true,
            "ra-param" => c.ra_param.push(val.to_string()),
            "no-dhcpv6-interface" => c.no_dhcpv6_interface.push(val.to_string()),
            "dhcp-relay" => c.dhcp_relay.push(val.to_string()),
            "dhcp-duid" => c.dhcp_duid = val.to_string(),
            "quiet-ra" => c.quiet_ra = true,
            "quiet-dhcp6" => c.quiet_dhcp6 = true,

            "enable-tftp" => c.enable_tftp = true,
            "tftp-root" => c.tftp_root = val.to_string(),

            "log-queries" => c.log_queries = true,
            "log-dhcp" => c.log_dhcp = true,
            "log-facility" => c.log_facility = val.to_string(),
            "log-async" => c.log_async = true,

            "conf-dir" => c.conf_dir = val.to_string(),
            "pid-file" => c.pid_file = val.to_string(),

            _ => c.extra_lines.push(line.to_string()),
        }
    }

    c
}

/// 生成 dnsmasq.conf 内容。
pub fn render_config(c: &DnsmasqConfig) -> String {
    let mut out = Vec::<String>::new();

    out.push("# 由 dnsmasq-panel 生成".to_string());
    out.push(format!(
        "# 生成时间: {}",
        Local::now().format("%Y-%m-%d %H:%M:%S %z")
    ));
    out.push("# 修改请通过面板操作，或直接使用“原始配置”页面。".to_string());
    out.push(String::new());

    push_val(&mut out, "user", &c.user);
    push_val(&mut out, "group", &c.group);
    if let Some(p) = c.port {
        out.push(format!("port={}", p));
    }

    for v in &c.interface {
        push_val(&mut out, "interface", v);
    }
    for v in &c.except_interface {
        push_val(&mut out, "except-interface", v);
    }
    for v in &c.listen_address {
        push_val(&mut out, "listen-address", v);
    }
    if c.bind_interfaces {
        out.push("bind-interfaces".to_string());
    }
    if c.bind_dynamic {
        out.push("bind-dynamic".to_string());
    }
    out.push(String::new());

    if c.domain_needed {
        out.push("domain-needed".to_string());
    }
    if c.expand_hosts {
        out.push("expand-hosts".to_string());
    }
    if c.localise_queries {
        out.push("localise-queries".to_string());
    }
    push_val(&mut out, "local-ttl", &c.local_ttl);
    push_val(&mut out, "domain", &c.domain);
    push_val(&mut out, "local", &c.local_domain);
    if c.no_hosts {
        out.push("no-hosts".to_string());
    }
    out.push(String::new());

    if c.no_resolv {
        out.push("no-resolv".to_string());
    }
    push_val(&mut out, "resolv-file", &c.resolv_file);
    for v in &c.servers {
        push_val(&mut out, "server", v);
    }
    if let Some(n) = c.cache_size {
        out.push(format!("cache-size={}", n));
    }
    push_val(&mut out, "neg-ttl", &c.neg_ttl);
    push_val(&mut out, "max-cache-ttl", &c.max_cache_ttl);
    push_val(&mut out, "min-cache-ttl", &c.min_cache_ttl);
    push_val(&mut out, "dns-forward-max", &c.dns_forward_max);
    if c.stop_dns_rebind {
        out.push("stop-dns-rebind".to_string());
    }
    for v in &c.rebind_domain {
        push_val(&mut out, "rebind-domain-ok", v);
    }
    out.push(String::new());

    if c.dnssec {
        out.push("dnssec".to_string());
    }
    if c.dnssec_check_unsigned {
        out.push("dnssec-check-unsigned".to_string());
    }
    if c.proxy_dnssec {
        out.push("proxy-dnssec".to_string());
    }
    if c.bogus_priv {
        out.push("bogus-priv".to_string());
    }
    for v in &c.bogus_nxdomain {
        push_val(&mut out, "bogus-nxdomain", v);
    }
    if c.filterwin2k {
        out.push("filterwin2k".to_string());
    }
    if c.filter_a {
        out.push("filter-A".to_string());
    }
    if c.filter_aaaa {
        out.push("filter-AAAA".to_string());
    }
    for v in &c.filter_rr {
        push_val(&mut out, "filter-rr", v);
    }
    if c.strict_order {
        out.push("strict-order".to_string());
    }
    if c.all_servers {
        out.push("all-servers".to_string());
    }
    if c.local_service {
        out.push("local-service".to_string());
    }
    push_val(&mut out, "edns-packet-max", &c.edns_packet_max);
    for v in &c.rev_server {
        push_val(&mut out, "rev-server", v);
    }
    push_val(&mut out, "servers-file", &c.servers_file);
    for v in &c.addn_hosts {
        push_val(&mut out, "addn-hosts", v);
    }
    for v in &c.address_records {
        push_val(&mut out, "address", v);
    }
    for v in &c.cname_records {
        push_val(&mut out, "cname", v);
    }
    for v in &c.ipset {
        push_val(&mut out, "ipset", v);
    }
    for v in &c.nftset {
        push_val(&mut out, "nftset", v);
    }
    for v in &c.auth_server {
        push_val(&mut out, "auth-server", v);
    }
    for v in &c.add_subnet {
        push_val(&mut out, "add-subnet", v);
    }
    out.push(String::new());

    if c.dhcp_authoritative {
        out.push("dhcp-authoritative".to_string());
    }
    for v in &c.dhcp_ranges {
        push_val(&mut out, "dhcp-range", v);
    }
    for v in &c.dhcp_options {
        push_val(&mut out, "dhcp-option", v);
    }
    for v in &c.dhcp_hosts {
        push_val(&mut out, "dhcp-host", v);
    }
    for v in &c.dhcp_ignore {
        push_val(&mut out, "dhcp-ignore", v);
    }
    push_val(&mut out, "dhcp-lease-max", &c.dhcp_lease_max);
    push_val(&mut out, "dhcp-leasefile", &c.lease_file);
    for v in &c.dhcp_options_force {
        push_val(&mut out, "dhcp-option-force", v);
    }
    for v in &c.dhcp_boot {
        push_val(&mut out, "dhcp-boot", v);
    }
    if c.read_ethers {
        out.push("read-ethers".to_string());
    }
    push_val(&mut out, "dhcp-hostsfile", &c.dhcp_hostsfile);
    push_val(&mut out, "dhcp-script", &c.dhcp_script);
    push_val(&mut out, "dhcp-scriptuser", &c.dhcp_scriptuser);
    if c.script_arp {
        out.push("script-arp".to_string());
    }
    if c.script_on_renewal {
        out.push("script-on-renewal".to_string());
    }
    if c.dhcp_rapid_commit {
        out.push("dhcp-rapid-commit".to_string());
    }
    if c.dhcp_fqdn {
        out.push("dhcp-fqdn".to_string());
    }
    if c.dhcp_ignore_clid {
        out.push("dhcp-ignore-clid".to_string());
    }
    push_flag_or_val(&mut out, "dhcp-ignore-names", &c.dhcp_ignore_names);
    if c.add_mac {
        out.push("add-mac".to_string());
    }
    if c.quiet_dhcp {
        out.push("quiet-dhcp".to_string());
    }
    out.push(String::new());

    if c.enable_ra {
        out.push("enable-ra".to_string());
    }
    for v in &c.ipv6_ranges {
        push_val(&mut out, "dhcp-range", v);
    }
    for v in &c.ra_param {
        push_val(&mut out, "ra-param", v);
    }
    for v in &c.dhcp_options6 {
        let normalized = normalize_option6(v);
        push_val(&mut out, "dhcp-option", &normalized);
    }
    for v in &c.dhcp_hosts6 {
        push_val(&mut out, "dhcp-host", v);
    }
    for v in &c.no_dhcpv6_interface {
        push_val(&mut out, "no-dhcpv6-interface", v);
    }
    for v in &c.dhcp_relay {
        push_val(&mut out, "dhcp-relay", v);
    }
    push_val(&mut out, "dhcp-duid", &c.dhcp_duid);
    if c.quiet_ra {
        out.push("quiet-ra".to_string());
    }
    if c.quiet_dhcp6 {
        out.push("quiet-dhcp6".to_string());
    }
    out.push(String::new());

    if c.enable_tftp {
        out.push("enable-tftp".to_string());
    }
    push_val(&mut out, "tftp-root", &c.tftp_root);
    out.push(String::new());

    if c.log_queries {
        out.push("log-queries".to_string());
    }
    if c.log_dhcp {
        out.push("log-dhcp".to_string());
    }
    push_val(&mut out, "log-facility", &c.log_facility);
    if c.log_async {
        out.push("log-async".to_string());
    }
    out.push(String::new());

    push_val(&mut out, "conf-dir", &c.conf_dir);
    push_val(&mut out, "pid-file", &c.pid_file);
    out.push(String::new());

    if !c.extra_lines.is_empty() {
        out.push("# 其他自定义指令".to_string());
        out.extend(c.extra_lines.iter().cloned());
        out.push(String::new());
    }

    out.join("\n")
}

pub fn load_from_file(path: &Path) -> Result<DnsmasqConfig> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(parse_config(&s)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(DnsmasqConfig::default()),
        Err(e) => Err(e).with_context(|| format!("读取配置失败: {}", path.display())),
    }
}

pub fn read_raw(path: &Path) -> Result<String> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e).with_context(|| format!("读取配置失败: {}", path.display())),
    }
}

fn set_permissions(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        fs::set_permissions(path, fs::Permissions::from_mode(0o644))
            .with_context(|| format!("设置权限失败: {}", path.display()))?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

pub fn write_atomic(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("创建目录失败: {}", parent.display()))?;
    }
    let tmp = path.with_extension("dnsmasq-panel.tmp");
    fs::write(&tmp, content).with_context(|| format!("写入临时文件失败: {}", tmp.display()))?;
    set_permissions(&tmp)?;
    fs::rename(&tmp, path).with_context(|| format!("替换配置文件失败: {}", path.display()))?;
    Ok(())
}

pub fn create_backup(config_path: &Path, backup_dir: &Path) -> Result<Option<PathBuf>> {
    if !config_path.exists() {
        return Ok(None);
    }
    fs::create_dir_all(backup_dir)
        .with_context(|| format!("创建备份目录失败: {}", backup_dir.display()))?;
    let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let name = format!("dnsmasq.conf.bak.{}", stamp);
    let dest = backup_dir.join(name);
    fs::copy(config_path, &dest).with_context(|| format!("备份配置失败: {}", dest.display()))?;
    Ok(Some(dest))
}

pub fn restore_backup(config_path: &Path, backup: &Option<PathBuf>) -> Result<()> {
    match backup {
        Some(p) => {
            fs::copy(p, config_path).with_context(|| format!("回滚配置失败: {}", p.display()))?;
        }
        None => {
            if config_path.exists() {
                fs::remove_file(config_path)
                    .with_context(|| format!("删除新建配置失败: {}", config_path.display()))?;
            }
        }
    }
    Ok(())
}

pub fn ensure_parent(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("创建目录失败: {}", parent.display()))?;
    }
    Ok(())
}
