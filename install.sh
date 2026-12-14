#!/usr/bin/env bash
set -euo pipefail

if [[ "${EUID}" -ne 0 ]]; then
  echo "请用 root 运行：sudo bash install.sh"
  exit 1
fi

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN=/usr/local/bin/dnsmasq-panel
ENV_FILE=/etc/default/dnsmasq-panel
SERVICE_FILE=/etc/systemd/system/dnsmasq-panel.service

echo "==> 检查 dnsmasq"
if ! command -v dnsmasq >/dev/null 2>&1; then
  apt-get update
  apt-get install -y dnsmasq
fi

echo "==> 安装面板二进制"
if [[ "${SKIP_BUILD:-0}" == "1" ]]; then
  SRC="${BINARY_PATH:-${ROOT_DIR}/target/release/dnsmasq-panel}"
  if [[ ! -f "${SRC}" ]]; then
    echo "找不到预编译二进制：${SRC}"
    exit 1
  fi
  install -m 0755 "${SRC}" "${BIN}"
else
  if ! command -v cargo >/dev/null 2>&1; then
    apt-get update
    apt-get install -y cargo
  fi
  cargo build --release --manifest-path "${ROOT_DIR}/Cargo.toml"
  install -m 0755 "${ROOT_DIR}/target/release/dnsmasq-panel" "${BIN}"
fi

echo "==> 准备目录"
mkdir -p /etc/dnsmasq-panel/backups

echo "==> 准备环境变量文件"
# 从旧名称 dnsmasq-rs-panel 升级：沿用原有环境变量文件（保留密码），并清理旧二进制
if [[ ! -f "${ENV_FILE}" && -f /etc/default/dnsmasq-rs-panel ]]; then
  cp -p /etc/default/dnsmasq-rs-panel "${ENV_FILE}"
  echo "已从旧配置迁移：/etc/default/dnsmasq-rs-panel -> ${ENV_FILE}"
fi
rm -f /usr/local/bin/dnsmasq-rs-panel
if [[ ! -f "${ENV_FILE}" ]]; then
  PASS="$(openssl rand -hex 16 2>/dev/null || head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')"
  cat > "${ENV_FILE}" <<EOF
# dnsmasq-panel 配置
DNSMASQ_CONF=/etc/dnsmasq.conf
DNSMASQ_BACKUP_DIR=/etc/dnsmasq-panel/backups
PANEL_BIND=0.0.0.0:8080
PANEL_USER=admin
PANEL_PASS=${PASS}
EOF
  chmod 600 "${ENV_FILE}"
  echo "已生成随机密码。"
else
  echo "环境变量文件已存在，保持不变：${ENV_FILE}"
fi

echo "==> 安装 systemd 服务"
install -m 0644 "${ROOT_DIR}/deploy/dnsmasq-panel.service" "${SERVICE_FILE}"

if command -v systemctl >/dev/null 2>&1; then
  systemctl daemon-reload
  systemctl enable --now dnsmasq-panel.service
  echo "服务已启动：systemctl status dnsmasq-panel"
else
  echo "未检测到 systemd，请手动运行："
  echo "  set -a; source ${ENV_FILE}; set +a; ${BIN}"
fi

IP="$(hostname -I 2>/dev/null | awk '{print $1}' || true)"
PASS_VALUE="$(grep '^PANEL_PASS=' "${ENV_FILE}" | cut -d= -f2- || true)"

echo
echo "安装完成。"
echo "面板地址：http://${IP:-<设备IP>}:8080"
echo "用户名：$(grep '^PANEL_USER=' "${ENV_FILE}" | cut -d= -f2- || echo admin)"
echo "密码：${PASS_VALUE}"
echo
echo "安全提示：如从公网访问，请务必使用 HTTPS 反向代理并限制来源 IP。"
