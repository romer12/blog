#!/usr/bin/env bash
# =============================================================
# BlogMe 更新部署脚本：重新编译 + 滚动重启
# 用法：cd /opt/blogme && sudo bash deploy/update.sh
# 说明：数据库 blogme.sqlite3 与 config.toml 不受影响
# =============================================================
set -euo pipefail

APP_DIR="/opt/blogme"
SERVICE_NAME="blogme"

cd "${APP_DIR}"

echo "==> 编译 release"
cargo build --release

echo "==> 校验 config.toml 存在"
[ -f "${APP_DIR}/config.toml" ] || { echo "错误：缺少 config.toml"; exit 1; }

echo "==> 重启服务"
systemctl restart ${SERVICE_NAME}

sleep 1
STATUS=$(systemctl is-active ${SERVICE_NAME} || true)
echo "服务状态: ${STATUS}"
[ "${STATUS}" = "active" ] || { echo "启动失败，查看日志：journalctl -u ${SERVICE_NAME} -n 50"; exit 1; }
echo "更新完成。"
