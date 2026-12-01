#!/usr/bin/env bash
# =============================================================
# BlogMe 一键部署脚本（Linux 云服务器，首次部署用）
#
# 用法：把整个项目上传到服务器（建议 /opt/blogme），然后：
#   cd /opt/blogme && sudo bash deploy/install.sh
#
# 做的事情：
#   1. 安装 Rust 工具链（若无）
#   2. cargo build --release 编译生产二进制
#   3. 创建非 root 专用用户 blogme 并赋权
#   4. 安装 systemd 服务（开机自启 + 崩溃自动重启）
#   5. 防火墙放行服务端口
# =============================================================
set -euo pipefail

# ---------- 可按需修改的变量 ----------
APP_DIR="/opt/blogme"                 # 项目安装目录（本脚本假定项目就在这里）
SERVICE_NAME="blogme"
SERVICE_USER="blogme"
RUN_MODE="release"
# --------------------------------------

echo "==> [1/6] 检查 Rust 工具链"
if ! command -v cargo >/dev/null 2>&1; then
    echo "    未找到 cargo，正在安装 Rust（官方 rustup，可能需要几分钟）..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal
    . "$HOME/.cargo/env"
else
    echo "    已安装：$(cargo --version)"
fi

echo "==> [2/6] 编译 release 二进制（首次编译约几分钟）"
cargo build --${RUN_MODE}

echo "==> [3/6] 创建运行用户 ${SERVICE_USER}（非 root，最小权限）"
if ! id "${SERVICE_USER}" >/dev/null 2>&1; then
    useradd --system --home-dir "${APP_DIR}" --shell /usr/sbin/nologin "${SERVICE_USER}"
    echo "    用户 ${SERVICE_USER} 已创建"
else
    echo "    用户已存在，跳过"
fi

echo "==> [4/6] 配置目录权限"
# 数据库、静态缓存需要写权限；源码目录本身归 root，防篡改
chown -R root:root "${APP_DIR}"
chown -R "${SERVICE_USER}:${SERVICE_USER}" "${APP_DIR}" 2>/dev/null || true
mkdir -p "${APP_DIR}/.static-cache/assets"
chown -R "${SERVICE_USER}:${SERVICE_USER}" "${APP_DIR}/.static-cache"
touch "${APP_DIR}/blogme.sqlite3" 2>/dev/null || true
chown "${SERVICE_USER}:${SERVICE_USER}" "${APP_DIR}/blogme.sqlite3" 2>/dev/null || true

echo "==> [5/6] 安装 systemd 服务（开机自启）"
cp "${APP_DIR}/deploy/${SERVICE_NAME}.service" /etc/systemd/system/${SERVICE_NAME}.service
systemctl daemon-reload
systemctl enable ${SERVICE_NAME}
systemctl restart ${SERVICE_NAME}

echo "==> [6/6] 防火墙放行服务端口"
# 从 config.toml 读取端口（默认 16891）
PORT=$(grep -oP '^port\s*=\s*\K\d+' "${APP_DIR}/config.toml" 2>/dev/null || echo "16891")
if command -v ufw >/dev/null 2>&1 && ufw status >/dev/null 2>&1; then
    ufw allow "${PORT}/tcp" && echo "    ufw 已放行 ${PORT}/tcp"
elif command -v firewall-cmd >/dev/null 2>&1; then
    firewall-cmd --permanent --add-port="${PORT}/tcp" && firewall-cmd --reload && echo "    firewalld 已放行 ${PORT}/tcp"
else
    echo "    [!] 未检测到 ufw/firewalld。若是云服务器，请确保："
    echo "        1) 系统防火墙放行 TCP ${PORT}"
    echo "        2) 云厂商控制台的『安全组』放行 TCP ${PORT}（这一步最容易漏！）"
fi

sleep 1
STATUS=$(systemctl is-active ${SERVICE_NAME} || true)
echo ""
echo "=============================================================="
echo " 部署完成！服务状态: ${STATUS}"
echo "   查看日志:   journalctl -u ${SERVICE_NAME} -f"
echo "   重启服务:   sudo systemctl restart ${SERVICE_NAME}"
echo "   更新部署:   sudo bash ${APP_DIR}/deploy/update.sh"
echo ""
echo " 现在可通过 http://<服务器公网IP>:${PORT} 访问博客"
echo "=============================================================="
