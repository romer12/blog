#!/usr/bin/env bash
# 一键打包：把项目交叉编译成 Linux 静态二进制，输出到 release/blogme
#
# 用法：
#   bash build.sh          # 编译并输出 release/blogme
#   bash build.sh --tar    # 顺便打成 release/blogme-linux-x86_64.tar.gz
#
# 首次使用需要三条准备命令（缺什么脚本会提示）：
#   rustup target add x86_64-unknown-linux-musl
#   cargo install --locked cargo-zigbuild
#   pip install ziglang
set -euo pipefail

TARGET="x86_64-unknown-linux-musl"
BIN="target/$TARGET/release/blog-me-ssr"
OUT_DIR="release"
OUT_BIN="$OUT_DIR/blogme"
TARBALL="$OUT_DIR/blogme-linux-x86_64.tar.gz"

cd "$(dirname "$0")"

die() { printf '\033[31m✗ %s\033[0m\n' "$1" >&2; exit 1; }
info() { printf '\033[36m▸ %s\033[0m\n' "$1"; }
ok() { printf '\033[32m✓ %s\033[0m\n' "$1"; }

# ---------- 1. 检查工具链 ----------
command -v cargo >/dev/null 2>&1 || die "没有找到 cargo，请先安装 Rust：https://rustup.rs"

if ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
  die "缺少编译目标 $TARGET，请先执行：rustup target add $TARGET"
fi

if ! command -v cargo-zigbuild >/dev/null 2>&1; then
  die "缺少 cargo-zigbuild，请先执行：cargo install --locked cargo-zigbuild"
fi

# zig 可能在 PATH 里，也可能是 pip 装的 ziglang 包，最后兜底找 .tools/zig
find_zig_dir() {
  if command -v zig >/dev/null 2>&1; then dirname "$(command -v zig)"; return; fi
  local p
  for p in \
    "${ZIGDIR:-}" \
    "$(python3 -c 'import ziglang,os;print(os.path.dirname(ziglang.__file__))' 2>/dev/null || true)" \
    "$(python -c 'import ziglang,os;print(os.path.dirname(ziglang.__file__))' 2>/dev/null || true)" \
    ".tools/zig"; do
    if [ -n "$p" ] && { [ -x "$p/zig" ] || [ -x "$p/zig.exe" ]; }; then echo "$p"; return; fi
  done
}
FOUND_ZIG="$(find_zig_dir || true)"
[ -n "$FOUND_ZIG" ] || die "没有找到 zig，请先执行：pip install ziglang（或把 zig 加入 PATH）"
export PATH="$FOUND_ZIG:$PATH"

# ---------- 2. 编译 ----------
info "开始交叉编译 $TARGET（首次约 8-10 分钟，之后改代码只需几十秒）"
cargo zigbuild --release --target "$TARGET"
[ -f "$BIN" ] || die "编译结束但没找到产物：$BIN"

# ---------- 3. 校验：必须是静态链接 ----------
if readelf -l "$BIN" 2>/dev/null | grep -q INTERP; then
  die "产物不是静态链接（存在 INTERP 段），检查 zig 是否生效"
fi

mkdir -p "$OUT_DIR"
cp "$BIN" "$OUT_BIN"
chmod 755 "$OUT_BIN"

SIZE="$(wc -c < "$OUT_BIN" | tr -d ' ')"
SIZE_MB="$(awk "BEGIN{printf \"%.1f\", $SIZE/1048576}")"
ok "已生成 $OUT_BIN（${SIZE_MB} MB，静态链接，任意 Linux 发行版可直接运行）"
ok "sha256：$(sha256sum "$OUT_BIN" | cut -d' ' -f1)"

# ---------- 4. 可选：打成 tar.gz ----------
if [ "${1:-}" = "--tar" ]; then
  STAGE="$OUT_DIR/blogme-linux-x86_64"
  rm -rf "$STAGE"
  mkdir -p "$STAGE"
  cp "$OUT_BIN" "$STAGE/blogme"
  cp deploy/blogme.service config.prod.toml deploy/setup-single-binary.sh "$STAGE/"
  tar -czf "$TARBALL" -C "$STAGE" blogme blogme.service config.prod.toml setup-single-binary.sh
  ok "已打包 $TARBALL"
fi

printf '\n上传到服务器后：\n'
printf '  chmod +x blogme && ./blogme        # 前台试跑\n'
printf '  sudo bash setup-single-binary.sh   # 装成开机自启（仅 tar.gz 包里有这个脚本）\n'
