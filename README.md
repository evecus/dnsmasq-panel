# dnsmasq-panel

用 Rust 编写的 dnsmasq 管理 / 配置面板，面向 Debian 类旁路由场景。Web 页面全部由 `.rs` 文件生成，不依赖外部模板文件。

## 功能

- **概览**：服务运行状态、监听端口、缓存大小、DHCP/静态租约数量、IPv6/RA 状态、最近日志。
- **租约管理**：查看当前 DHCP 租约，增删 IPv4/IPv6 静态租约，保存时自动备份与语法校验。
- **结构化配置**：
  - 基本运行用户、用户组、端口
  - 接口监听、排除接口、监听地址、`bind-interfaces` / `bind-dynamic`
  - `domain-needed`、`expand-hosts`、`localise-queries`、`domain`、`local`
  - 上游 DNS、`no-resolv`、`resolv-file`、缓存与 TTL、DNS rebinding 防护
  - DHCPv4 地址池、DHCP options、静态租约、忽略规则、租约文件
  - IPv6/RA：`enable-ra`、SLAAC/有状态/无状态 DHCPv6、`ra-param`、DHCPv6 选项、IPv6 静态租约、`no-dhcpv6-interface`、`dhcp-relay`、`dhcp-duid`
  - OpenWrt 兼容选项：DNSSEC、`bogus-priv`、`filter-A/AAAA`、`strict-order`、`all-servers`、`local-service`、`rev-server`、`addn-hosts`、`address`/`cname`/`ipset`/`nftset`、`dhcp-option-force`、`dhcp-boot`、`dhcp-script`、`rapid-commit`、`add-mac` 等
  - TFTP / PXE 网络启动
  - 日志开关与日志文件
  - `conf-dir`、`pid-file`
- **原始配置编辑**：任意 dnsmasq 指令均可编辑，覆盖面板未结构化的全部配置项（`address=`、`cname=`、`srv-record=`、`txt-record=`、`ipset=`、`nftset=` 等）。
- **安全保存**：每次保存前自动备份，写入采用临时文件 + 原子替换；保存后自动执行 `dnsmasq --test`，失败则自动回滚。
- **服务管理**：启动、停止、重启、配置语法测试。
- **日志**：优先 `journalctl`，自动回退到 `/var/log/dnsmasq.log` 或 `/var/log/syslog`。
- **备份管理**：自动备份列表与下载。
- **基础认证**：HTTP Basic Auth，可通过环境变量设置账号密码。

## 目录结构

```text
dnsmasq-panel/
├── Cargo.toml
├── src/
│   ├── main.rs        # 启动与环境变量
│   ├── handlers.rs    # 路由、认证、表单处理
│   ├── config.rs      # dnsmasq 配置模型、解析、生成、备份
│   ├── service.rs     # systemctl / dnsmasq --test / 日志
│   └── html.rs        # 所有 HTML 页面（由 Rust 生成）
├── deploy/
│   ├── dnsmasq-panel.service   # systemd 服务名：dnsmasq-panel
│   └── default-env
├── install.sh
└── README.md
```

## 快速开始

```bash
cd /workspace/dnsmasq-panel
cargo build --release
```

开发测试（不操作真实的 `/etc/dnsmasq.conf`）：

```bash
DNSMASQ_CONF=/tmp/dnsmasq.conf \
DNSMASQ_BACKUP_DIR=/tmp/dnsmasq-backups \
PANEL_BIND=127.0.0.1:8080 \
PANEL_USER=admin \
PANEL_PASS=change-me \
./target/release/dnsmasq-panel
```

浏览器打开 <http://127.0.0.1:8080>，输入账号密码。

## 环境变量

| 变量 | 默认值 | 说明 |
|---|---|---|
| `DNSMASQ_CONF` | `/etc/dnsmasq.conf` | dnsmasq 主配置文件路径 |
| `DNSMASQ_BACKUP_DIR` | `/etc/dnsmasq-panel/backups` | 配置备份目录 |
| `PANEL_BIND` | `0.0.0.0:8080` | 面板监听地址 |
| `PANEL_USER` / `DNSMASQ_PANEL_USER` | `admin` | 面板用户名 |
| `PANEL_PASS` / `DNSMASQ_PANEL_PASS` | `admin` | 面板密码 |

> 默认账号密码为 `admin/admin`，生产环境务必修改。

## Debian 旁路由部署

以 root 执行：

```bash
bash install.sh
```

脚本会完成：

1. 安装 `dnsmasq`
2. 编译并安装二进制到 `/usr/local/bin/dnsmasq-panel`
3. 生成 `/etc/default/dnsmasq-panel`（含随机密码）
4. 安装并启用 systemd unit
5. 输出面板访问地址与密码

查看密码：

```bash
grep PANEL_PASS /etc/default/dnsmasq-panel
```

常用操作：

```bash
systemctl status dnsmasq-panel
systemctl restart dnsmasq-panel
journalctl -u dnsmasq-panel -f
```

## 安全建议

- 面板默认监听 `0.0.0.0:8080`，若只对内网开放，请配合防火墙限制来源 IP。
- 公网访问请使用 Nginx / Caddy 反向代理并启用 HTTPS。
- 修改默认密码，并避免在配置文件中明文共享密码。
- 本面板会以运行进程权限执行 `systemctl` 和写配置文件，建议仅运行在受信任的内网旁路由上。

## 旁路由注意事项

- 若 Debian 上启用了 `systemd-resolved` 并占用 53 端口，需要先停用或修改其监听配置，再启动 dnsmasq。
- DHCP 服务建议只在一个实例上开启，避免与主路由 DHCP 冲突。旁路由常见做法是：主路由分配网关给自己，旁路由只做 DNS + DHCP 权威，或使用网关/代理转发。
- 修改 DHCP 配置后建议先点击“测试配置”，确认无误后再重启服务。

IPv6/RA 常见配置示例：

```conf
enable-ra
dhcp-range=::,constructor:br-lan,slaac,64,12h
ra-param=br-lan,mtu:1500,60,1800
dhcp-option=option6:dns-server,[::]
```

有状态 DHCPv6 可改为：

```conf
dhcp-range=2001:db8:1::100,2001:db8:1::200,64,24h
```

> `[::]` 表示运行 dnsmasq 这台机器的 global IPv6 地址。IPv6 前缀长度不会自动推导，默认 64。

## 配置能力说明

dnsmasq 的指令数量非常多。本面板采用两层设计：

1. **结构化区域**覆盖旁路由最常用、最容易配错的选项；
2. **“其他任意 dnsmasq 指令”文本框**原样保留所有未识别指令。

因此，即使某条指令没有单独的表单项，也可以通过原始配置或高级文本框完整配置，不会被面板丢弃。

## 现有配置的读取方式

- 面板启动后读取 `DNSMASQ_CONF`（默认 `/etc/dnsmasq.conf`）里**已有的内容**并填入表单，不会覆盖或重写现有设置。
- 文件里没写的指令，保存后也**不会**被自动补上（不再注入 `resolv-file`、`pid-file`、`log-facility`、`dhcp-leasefile`、`cache-size`、`port` 等默认值）。表单里留空即表示不写该指令。
- 面板只读取主配置文件本身；`conf-dir` 指向的 `/etc/dnsmasq.d/*.conf` 不会被解析进表单，那里的配置继续由 dnsmasq 生效，需在对应文件里修改。
- 只有配置文件不存在时，面板才会生成一份带默认值的初始配置。
- 保存只改配置文件，不会自动重启 dnsmasq；确认“测试配置”通过后，请手动点击“重启”使其生效。

## 已知限制

- 原始配置页面是整文件编辑，暂不提供逐行差异对比。
- RA 常用参数已结构化；Mobile IPv6 / Home Agent 等 radvd 专有细项需写入原始配置。
- 不直接管理 OpenWrt UCI（`/etc/config/dhcp`）；本面板直接生成 Debian 上的 `dnsmasq.conf`。
- 不管理 OpenWrt 的 `network`、`firewall`、`odhcpd` 配置；多 dnsmasq 实例也需手工拆分配置文件。
- 按接口建模的 DHCP pool 仍以 `dhcp-range` / tag 文本框表达，没有 UCI 风格的池对象。
- 日志读取依赖 `journalctl` 或系统日志文件权限。
- 非 systemd 环境会尝试回退到 `/etc/init.d/dnsmasq` 或 `service dnsmasq`。

## 许可证

MIT
