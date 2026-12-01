#!/usr/bin/env bash
# BlogMe 单二进制一键部署脚本
# 作用：安装二进制 → 创建运行用户 → 注册 systemd 服务（开机自启 + 后台运行 + 崩溃 3 秒自动拉起）
#
# 用法（在服务器上，sudo 运行）：
#   sudo bash setup-single-binary.sh /tmp/blogme-linux-x86_64.tar.gz   # 发布包
#   sudo bash setup-single-binary.sh /tmp/blogme                       # 或裸二进制
#   sudo bash setup-single-binary.sh                                   # 或二进制已在 /opt/blogme
#
# 可选环境变量：BLOGME_INSTALL_DIR（默认 /opt/blogme）
set -euo pipefail

INSTALL_DIR="${BLOGME_INSTALL_DIR:-/opt/blogme}"
PKG="${1:-}"

if [[ $EUID -ne 0 ]]; then
  echo "请用 sudo 运行本脚本" >&2
  exit 1
fi

# 1. 安装二进制
mkdir -p "$INSTALL_DIR"
if [[ -n "$PKG" ]]; then
  if [[ "$PKG" == *.tar.gz || "$PKG" == *.tgz ]]; then
    echo ">> 解压 $PKG 到 $INSTALL_DIR"
    tar -xzf "$PKG" -C "$INSTALL_DIR"
  elif [[ -f "$PKG" ]]; then
    echo ">> 复制 $PKG 到 $INSTALL_DIR/blogme"
    cp -f "$PKG" "$INSTALL_DIR/blogme"
  else
    echo "文件不存在: $PKG" >&2
    exit 1
  fi
fi
if [[ ! -x "$INSTALL_DIR/blogme" ]]; then
  echo "未找到可执行文件 $INSTALL_DIR/blogme" >&2
  exit 1
fi
chmod +x "$INSTALL_DIR/blogme"

# 2. 创建非 root 运行用户（已存在则跳过）
id blogme &>/dev/null || useradd -r -s /usr/sbin/nologin blogme

# 3. 写入 systemd 服务单元（开机自启 + 崩溃自动重启 + 非 root 绑定 80 端口）
echo ">> 写入 /etc/systemd/system/blogme.service"
tee /etc/systemd/system/blogme.service >/dev/null <<EOF
[Unit]
Description=BlogMe SSR blog (single binary)
After=network-online.target
Wants=network-online.target

[Service]
User=blogme
Group=blogme
WorkingDirectory=$INSTALL_DIR
Environment=BLOGME_ROOT=$INSTALL_DIR
ExecStart=$INSTALL_DIR/blogme
Restart=always
RestartSec=3
AmbientCapabilities=CAP_NET_BIND_SERVICE
CapabilityBoundingSet=CAP_NET_BIND_SERVICE
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=$INSTALL_DIR

[Install]
WantedBy=multi-user.target
EOF

# 4. 启动并设为开机自启
systemctl daemon-reload
systemctl enable --now blogme

# 5. 状态确认
sleep 1
if systemctl is-active --quiet blogme; then
  echo ">> blogme 服务已启动并设为开机自启"
else
  echo "!! 服务未能启动，请查看日志：journalctl -u blogme -n 50 --no-pager" >&2
  exit 1
fi

echo
echo "完成！访问 http://<服务器公网IP>（80 端口）"
echo "实时日志：journalctl -u blogme -f"
echo "提醒：云控制台安全组需放行 80 端口；首次部署请先到 /register 注册作者账号，"
echo "      然后在 $INSTALL_DIR 放一份 allow_registration=false 的 config.toml 并重启服务。"
