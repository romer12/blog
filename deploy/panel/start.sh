#!/bin/sh
# BlogMe 面板部署启动脚本（Wispbyte / Pterodactyl / 任意容器面板通用）
# 用法：把 blogme 与本脚本放在同一目录，Startup command 填：sh start.sh
#
# 行为：
#   1. 切到脚本所在目录（面板的 /home/container 之类）
#   2. 补可执行位（文件管理器上传常常丢失 +x）
#   3. 运行目录默认为当前目录（数据库 blogme.sqlite3 会生成在这里，可持久化）
#   4. 端口：BLOGME_PORT > PORT > SERVER_PORT > 8080（面板一般注入 PORT / SERVER_PORT）
#   5. exec 启动，进程号交给面板托管，停止/重启信号能直达程序

cd "$(dirname "$0")" || exit 1

chmod +x ./blogme 2>/dev/null

if [ -z "${BLOGME_ROOT:-}" ]; then
  BLOGME_ROOT="$(pwd)"
fi
export BLOGME_ROOT

if [ -z "${BLOGME_PORT:-}" ]; then
  if [ -n "${PORT:-}" ]; then
    BLOGME_PORT="$PORT"
  elif [ -n "${SERVER_PORT:-}" ]; then
    BLOGME_PORT="$SERVER_PORT"
  else
    BLOGME_PORT=8080
  fi
fi
export BLOGME_PORT

echo "[blogme] 运行目录: $BLOGME_ROOT  端口: $BLOGME_PORT"
exec ./blogme
