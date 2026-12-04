# BlogMe SSR —— 常用命令封装
#
# 直接执行 `make` 会列出全部目标；规则行 `##` 后面的文字就是帮助里的说明。
# 这只是「开发 / 打包」入口，不负责部署：发布产物仍是单文件 release/blogme，
# 上传服务器后按 README 的方式装成 systemd 服务。
#
# Windows 上的 mingw 版 make 会把交给 shell 的命令行参数按系统代码页转换，
# 直接在命令里写中文会变乱码。所以中文只出现在注释、## 说明和下面的 #HELP# 行里，
# 统一由 awk 从本文件读取——shell 命令一律保持 ASCII。

#HELP# 用法：make <目标>      变量可覆盖，例如 make run PORT=3006
#HELP#
#HELP# 开发：  make run  make check  make fmt  make clippy
#HELP# 发布：  make pkg（单文件二进制） / make tar（含服务与安装脚本） / make sha（校验哈希）
#HELP#

CARGO     ?= cargo
TARGET    ?= x86_64-unknown-linux-musl
OUT_BIN   := release/blogme
TARBALL   := release/blogme-linux-x86_64.tar.gz

# Windows 上显式指定 sh，否则 make 可能退回 cmd.exe，导致整块食谱语法失效
ifeq ($(OS),Windows_NT)
SHELL := sh
endif

.DEFAULT_GOAL := help
# release 同时是目录名，声明成 .PHONY 才不会因「目录已存在」被跳过
.PHONY: help setup run build check fmt clippy test release pkg tar sha clean clean-pkg

help:  ## 显示这份帮助
	@awk '/^#HELP#/ { sub(/^#HELP# ?/, ""); print; next } \
	      /^[A-Za-z0-9_-]+:[ \t]+## / { \
	        name = $$0; sub(/:.*/, "", name); \
	        desc = $$0; sub(/^[^:]+:[ \t]+## /, "", desc); \
	        printf "  \033[36m%-10s\033[0m %s\n", name, desc }' $(MAKEFILE_LIST)

setup:  ## 首次准备：musl 目标 + cargo-zigbuild + zig（只跑一次）
	rustup target add $(TARGET)
	$(CARGO) install --locked cargo-zigbuild
	pip install ziglang

run:  ## 本地调试运行（cargo run，端口读 config.toml）
	$(if $(PORT),BLOGME_PORT=$(PORT) ,)$(CARGO) run

build:  ## 编译本机 debug 版（cargo build）
	$(CARGO) build

check:  ## 只做类型检查，不产出二进制（比 build 快）
	$(CARGO) check --all-targets

fmt:  ## 格式化源码
	$(CARGO) fmt --all

clippy:  ## 静态检查
	$(CARGO) clippy --all-targets

test:  ## 跑测试
	$(CARGO) test

release:  ## 编译本机 release 版，仅供本机调试，不是发布包
	$(CARGO) build --release

pkg:  ## 打包：交叉编译成 Linux 静态二进制 → release/blogme
	bash build.sh

tar:  ## 打包并生成部署 tar.gz（含 systemd 服务与安装脚本）
	bash build.sh --tar

sha:  ## 显示发布产物的大小与 sha256
	@test -f $(OUT_BIN) || { printf 'release/blogme not found - run: make pkg\n' >&2; exit 1; }
	@SIZE=$$(wc -c < $(OUT_BIN) | tr -d ' '); \
	 MB=$$(awk "BEGIN{printf \"%.1f\", $$SIZE/1048576}"); \
	 printf 'file    %s\nsize    %s bytes (%s MB)\nsha256  %s\n' \
	   "$(OUT_BIN)" "$$SIZE" "$$MB" "$$(sha256sum $(OUT_BIN) | cut -d' ' -f1)"

clean:  ## 清掉编译缓存 target/（不动发布产物）
	$(CARGO) clean

clean-pkg:  ## 删掉 release/ 下的打包产物
	rm -rf $(OUT_BIN) $(TARBALL) release/blogme-linux-x86_64

#HELP#
#HELP# 上传后：chmod +x blogme && ./blogme（前台试跑）/ sudo bash setup-single-binary.sh（装成开机自启）
