# BlogMe

Rust + SQLite 服务端渲染（SSR）博客。没有后台管理：注册登录后直接在前端 `/write` 写文章，在 `/manage` 管理草稿、发布、撤回和删除，在 `/profile` 修改个人资料。

## 运行

```bash
cargo run                 # 在项目根目录执行
# 打开 http://localhost:<port>，端口以 config.toml 的 [server].port 为准（当前 3005）
```

首次启动会自动建库（`blogme.sqlite3`），并把编译期内嵌的初始文章、标签、评论、友链、留言与关于内容灌入数据库。已有数据库不会重复灌入；想恢复初始内容，删除数据库文件后重启即可。新库不带任何账号，需先把 `config.toml` 的 `allow_registration` 设为 `true` 重启，注册第一个作者账号后再改回 `false`。

## 配置

所有可调整项都在根目录 `config.toml`：

```toml
[server]
host = "0.0.0.0"
port = 3000
trust_proxy = false           # 部署在可信反向代理（nginx 等）之后才设 true；
                              # false 时限流/验证码身份使用真实连接地址，防伪造 XFF 绕过限流

[auth]
# 关闭后注册接口与注册页都会被禁用，已有账号仍可登录
allow_registration = true
secure_cookie = false         # HTTPS 部署时设 true：会话 Cookie 追加 Secure 标志

[captcha]
enabled = true
captcha_type = "random"       # click=文字点选 / slider=滑块拼图 / random=两者随机
ttl_secs = 300                # 挑战有效期（秒）
max_attempts = 3              # 单个挑战最多校验次数
file_path = ""                # 留空=内存存储；单机多进程可填目录（如 "captcha-store"）
```

## 目录结构

```
blog/
├── Cargo.toml / Cargo.lock   # Rust crate 与依赖锁
├── config.toml               # 本地开发配置（端口、注册开关、验证码参数）
├── config.prod.toml          # 生产配置模板（编译期内嵌为默认配置）
├── src/                      # SSR 服务源码
│   ├── captcha.rs            # 可复用图形验证码封装（基于 poster-rust）
│   ├── config.rs             # 配置加载
│   ├── seed_data.rs          # 编译期内嵌的初始数据（替代 seed.json）
│   └── ...                   # 路由、模板、数据库、API、Markdown
├── static/assets/            # 前端 CSS / JS，由 /static/assets/ 提供
│   └── captcha.js            # 图形验证码客户端（滑块/点选，可复用）
├── build.sh                  # 一键打包：交叉编译并输出 release/blogme
├── deploy/                   # 部署资产：systemd 单元、单机安装脚本、面板启动脚本
├── release/                  # 打包产物（现场生成，已忽略）
├── README.md
├── .gitignore / .gitattributes
├── blogme.sqlite3*           # 运行时数据库（已忽略）
├── .static-cache/            # 带 hash 的静态资源缓存（已忽略）
└── target/                   # Cargo 构建产物（已忽略）
```

## 页面与接口

- 页面：`/`、`/posts/:slug`、`/tags`、`/tags/:slug`、`/archives`、`/links`、`/about`、`/login`、`/register`、`/write`、`/manage`、`/profile`、`/preview/:id`
- 附加：`sitemap.xml`、`rss.xml`、`robots.txt`、`/healthz`、`/readyz`，旧 `post-*.html` 等链接 301 到新路由
- API：同源 `/api/v1/*`，响应体 `{ code, message, data }`，写接口带 `X-CSRF-Token` / `X-Timestamp` / `X-Nonce`
- 文章 CRUD：`/api/v1/me/posts`（含草稿/发布状态切换与乐观锁），仅作者本人可见
- 认证：HttpOnly Cookie `blogme_sid` + CSRF 校验，argon2id 密码哈希

## 个人资料

登录后从右上角头像菜单进入 `/profile`，可编辑：

- **显示昵称**：展示在作者卡片与关于页。
- **联系方式**：填邮箱会自动渲染成 `mailto:` 链接；其他文本（微信 / QQ 等）作为纯文本展示。
- **GitHub 地址**：留空则不显示图标，仅允许 `http://` / `https://`。
- **个人介绍**：Markdown，保存后立即渲染到 `/about` 页面；编辑页提供「预览介绍」按钮。

资料存于 `settings` 表：`GET /api/v1/me/profile` 读取、`PUT /api/v1/me/profile` 保存（需登录 + CSRF/防重放校验）；公开接口 `GET /api/v1/site/config` 同步返回 `contact` / `githubUrl` / `author`。

## 注册开关与图形验证码

- `allow_registration = false` 时：`/register` 页面与 `/api/v1/auth/register` 都返回 403，登录页不再显示注册入口。
- 登录/注册页使用 **poster-rust** 提供的图形验证码：`captcha_type` 可选文字点选 `click`、滑块拼图 `slider` 或两者随机 `random`。挑战一次性消费，带有效期、最多校验次数与跨 key 限流。
- 采用"二次校验"：前端从 `GET /api/v1/captcha/challenge` 取挑战（返回 `key` / `type` / `image` / `extra`），完成交互后把 `{ key, answer }` 作为 `captcha` 字段随登录/注册请求提交，服务端校验后才放行。答案只在服务端存储，不返回前端。
  - 滑块答案：`{ "Slider": <拼图块 x 坐标> }`；点选答案：`{ "Click": [[x,y], ...] }`（按提示顺序）
- 无 JavaScript 时无法完成图形交互，登录/注册表单会提示开启 JS；把 `captcha.enabled` 设为 `false` 可关闭验证码。
- 其他模块复用：后端 `st.captcha.issue()` / `st.captcha.verify(&solution, identity)`；前端 `new GraphicCaptcha(form)`，取 `solution()` 作为 `captcha` 字段。另有独立校验接口 `POST /api/v1/captcha/verify`（请求体 `{ key, answer }`）。
- 存储默认进程内；多实例部署可开启 poster-rust 的 `redis` feature 并换用 `RedisStorage`，或让多个 worker 共享 `file_path` 目录。

## 构建与打包

### 速查：make 目标

根目录的 `Makefile` 把常用命令收成了几个目标，直接执行 `make` 就会列出全部（含说明）：

| 目标 | 作用 |
|---|---|
| `make run` | 本地调试运行（`cargo run`，端口读 `config.toml`），`make run PORT=3006` 可临时换端口 |
| `make check` | 只做类型检查，不产出二进制，比 `build` 快 |
| `make build` / `make release` | 编译本机 debug / release 版，仅供本机调试，**不是发布包** |
| `make fmt` / `make clippy` / `make test` | 格式化 / 静态检查 / 跑测试 |
| `make pkg` | 打包：交叉编译成 Linux 静态二进制 → `release/blogme` |
| `make tar` | 打包并生成部署 tar.gz（含 systemd 服务与安装脚本） |
| `make sha` | 打印产物大小与 sha256，上传前核对用 |
| `make setup` | 首次准备：`rustup target add` + `cargo-zigbuild` + `ziglang` 一次装齐 |
| `make clean` / `make clean-pkg` | 清编译缓存 `target/` / 清 `release/` 下的产物 |

`make pkg`、`make tar` 内部调用的就是下面的 `build.sh`，两条路等价，任选其一；`build.sh` 里的校验（静态链接、sha256）照样执行。

> Windows 上需要 `make`：Git Bash 环境通常带 `mingw32-make`，也可以 `make` 别名指过去；Linux / macOS 自带或 `apt install make`。

### 一条命令打包

```bash
bash build.sh          # 产出 release/blogme（Linux 静态二进制）
bash build.sh --tar    # 额外产出 release/blogme-linux-x86_64.tar.gz（含 systemd 服务与安装脚本）
```

产物 `release/blogme` 是**静态链接**的单文件：CSS/JS 静态资源和生产配置都已编译内嵌，服务器上不需要 nginx、caddy、glibc 或任何运行时，上传后 `chmod +x blogme && ./blogme` 就能跑。

脚本会自动找 zig、编译、校验是否为静态链接、复制到 `release/` 并打印 sha256；缺工具时会直接告诉你该装什么。

### 首次准备（只做一次）

```bash
rustup target add x86_64-unknown-linux-musl   # 增加 Linux 编译目标
cargo install --locked cargo-zigbuild         # 交叉编译 rusqlite 里的 C（SQLite）需要它
pip install ziglang                           # 提供 zig 编译器（也可自行下载后加入 PATH）
```

zig 的查找顺序：`PATH` → pip 装的 `ziglang` 包 → 项目下 `.tools/zig`；也可以显式指定：

```bash
ZIGDIR=/path/to/zig bash build.sh
```

### 脚本等价的手动命令

想自己一步步敲，就是这两条：

```bash
# 编译（musl 静态链接）
cargo zigbuild --release --target x86_64-unknown-linux-musl

# 复制成发布产物
cp target/x86_64-unknown-linux-musl/release/blog-me-ssr release/blogme
```

校验（`build.sh` 已内置这一步）：

```bash
readelf -l release/blogme | grep -c INTERP   # 期望输出 0：没有动态链接器 = 静态链接
```

### 本地开发

```bash
cargo run                 # 调试运行，端口取 config.toml 的 [server].port
cargo build --release     # 编译本机平台二进制，仅用于本机调试，不是发布包
```

运行期只有两处外部依赖，且都可内嵌：

- **静态资源**：`static/assets/` 存在时优先读磁盘（改 CSS/JS 刷新即可见，**不用重编译**）；目录不存在时用编译期 `include_bytes!` 内嵌的副本。
- **配置**：优先级 `BLOGME_CONFIG`（外部路径）> `$BLOGME_ROOT/config.toml` > `$BLOGME_ROOT/config.prod.toml` > 编译期内嵌的 `config.prod.toml`。

### 打包前必看

- **改过 `static/assets/` 必须重新跑 `bash build.sh`**：资源是编译期内嵌的，只改文件不重编译，发布包里仍是旧版本。
- `config.prod.toml`：`allow_registration`（线上建议 `false`）、端口、`secure_cookie` 是否符合预期。
- 主题颜色变量（`--accent`、`--post-card-title`、`--brand-grad` 等）是否是你想要的值。
- Windows 上编译前先停掉正在运行的本机服务，否则 `target/debug/*.exe` 被占用会卡住；被中断过的构建可删 `target/<profile>/.cargo-lock` 后重试。

### 按部署场景选发布形态

| 场景 | 需要的东西 | 命令 |
|---|---|---|
| 已有 systemd 的服务器，日常升级 | 单个 `release/blogme` | `bash build.sh`，上传覆盖后 `sudo systemctl restart blogme` |
| 服务器首次安装 | tar.gz（含服务文件与安装脚本） | `bash build.sh --tar`，解压后 `sudo bash setup-single-binary.sh` |
| 托管面板（Wispbyte / Pterodactyl 等） | `release/blogme` + `deploy/panel/start.sh` | `bash build.sh`，两个文件上传到面板目录 |

> 面板版 `start.sh` 必须是 **LF** 行尾（`.gitattributes` 已固定 `eol=lf`），否则会报 `\r: not found`。

## 部署到 Linux 云服务器（公网访问）

### 方式一：单二进制直跑（推荐，无需装任何东西）

发布包 `release/blogme-linux-x86_64.tar.gz` 内含**静态链接**的 Linux 二进制：CSS/JS 静态资源与生产配置已编译内嵌，不依赖 nginx/caddy、glibc 或任何运行时，服务器上传一个文件即可运行，监听 80 端口直接对外。打包命令见上面的 [构建与打包](#构建与打包)。

上传发布包后，服务器上一条命令完成「安装 + 开机自启 + 后台运行 + 崩溃自动重启」：

```bash
sudo bash setup-single-binary.sh /tmp/blogme-linux-x86_64.tar.gz
```

脚本内容等价于：解压到 `/opt/blogme` → 建 `blogme` 运行用户 → 写入 systemd 单元 → `systemctl enable --now`。安装目录可用环境变量 `BLOGME_INSTALL_DIR` 覆盖；也可裸传二进制 `sudo bash setup-single-binary.sh /tmp/blogme`。

<details><summary>不用脚本时，手动执行这段即可（内容与脚本一致）</summary>

```bash
sudo mkdir -p /opt/blogme && sudo tar -xzf blogme-linux-x86_64.tar.gz -C /opt/blogme && \
sudo useradd -r -s /usr/sbin/nologin blogme 2>/dev/null; \
sudo tee /etc/systemd/system/blogme.service >/dev/null <<'EOF'
[Unit]
Description=BlogMe SSR blog (single binary)
After=network-online.target
Wants=network-online.target

[Service]
User=blogme
Group=blogme
WorkingDirectory=/opt/blogme
Environment=BLOGME_ROOT=/opt/blogme
ExecStart=/opt/blogme/blogme
Restart=always
RestartSec=3
AmbientCapabilities=CAP_NET_BIND_SERVICE
CapabilityBoundingSet=CAP_NET_BIND_SERVICE
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/opt/blogme

[Install]
WantedBy=multi-user.target
EOF
sudo systemctl daemon-reload && sudo systemctl enable --now blogme
```

</details>

访问 `http://<服务器公网IP>`（80 端口）。日志：`journalctl -u blogme -f`。

说明：

- 数据库 `blogme.sqlite3` 自动创建于 `/opt/blogme`；生产配置默认**关闭注册**（`allow_registration = false`）。首次部署需要作者账号时，在 `/opt/blogme` 放一份 `config.toml`（参照 `config.prod.toml`，把 `allow_registration` 设为 `true`）重启，注册完再改回 `false` 重启即可——外部 `config.toml` 优先于内嵌配置。
- **云厂商安全组**务必放行 80 端口——外网不通最常见的原因。

### 方式二：源码部署（deploy/ 一键脚本）

`deploy/` 目录提供了源码编译部署方案：上传整个项目后 `sudo bash deploy/install.sh`，自动装 Rust → release 编译 → 建 blogme 运行用户 → 注册 systemd 服务 → 防火墙放行。适合不想在本地交叉编译的场景。

常用命令：

| 操作 | 命令 |
|---|---|
| 看实时日志 | `journalctl -u blogme -f` |
| 重启服务 | `sudo systemctl restart blogme` |
| 停止服务 | `sudo systemctl stop blogme` |
| 改代码后更新（源码部署） | `sudo bash deploy/update.sh` |

要点说明：

- **运行目录**：程序优先读取环境变量 `BLOGME_ROOT` 定位数据库与可选的 `config.toml`/`static/`；静态资源与生产配置已内嵌进二进制（`static/assets` 存在于磁盘时优先读磁盘，方便本地开发改样式）。
- **安全**：服务以非 root 专用用户 `blogme` 运行，并启用 systemd 沙箱（`ProtectSystem=strict` 等），数据库/静态缓存仅应用目录可写。
- **云厂商安全组**：系统防火墙之外，务必在云控制台「安全组」放行服务端口——这是外网不通最常见的原因。
- **建议加 HTTPS**：在服务前放 nginx/caddy 反代 443 → 服务端口，签发证书后把 `config.toml` 的 `secure_cookie` 设为 `true`、`trust_proxy` 设为 `true`（此时反代需正确传递 `X-Forwarded-For`）。

### 方式三：托管面板（Wispbyte / Pterodactyl 等容器面板）

免费/托管面板不给你 root，也不允许绑 80 端口，但可以直接跑静态二进制。`bash build.sh` 产出 `release/blogme`，再配上 `deploy/panel/start.sh` 就能跑。

步骤：

1. 面板 Files 里上传两个文件：`release/blogme` 和 `deploy/panel/start.sh`（都放根目录）。
2. Startup 页面把启动命令改为：`sh start.sh`，保存。
3. 启动服务器，Console 出现 `[blogme] 运行目录: ... 端口: ...` 与 `BlogMe SSR 已启动` 即成功。
4. 用面板给你的地址访问（通常是分配的子域名或 `IP:端口`）。

说明：

- **端口**：程序按 `BLOGME_PORT` > `PORT` > `SERVER_PORT` > `8080` 的顺序取端口，面板一般会注入 `PORT`/`SERVER_PORT`；如果面板只显示固定端口而不注入变量，就在 Startup 的环境变量里加一条 `PORT=<面板端口>`。
- **数据**：`blogme.sqlite3` 生成在 `start.sh` 所在目录（一般是 `/home/container`），重启不丢；换包升级只覆盖 `blogme` 一个文件即可。
- **注册开关**：面板里通常没有 `config.toml`，走的是二进制内嵌的生产配置（默认 `allow_registration = false`）。需要新建作者时，上传一份把该项改成 `true` 的 `config.toml` 到根目录重启，注册完删掉该文件（或改回 `false`）再重启。
- **常见报错**：`Exec format error` = 服务器架构不是 x86_64（需另编 arm64）；`Permission denied` = 启动命令没写 `sh`（务必用 `sh start.sh`，脚本内部会补可执行位）；`Address already in use` = 端口被面板注入的变量和固定配置冲突，删掉多余的环境变量。

## 实现要点

- 页面首屏由服务端渲染；SEO 输出 canonical / OG / JSON-LD，支持 ETag 304。
- Markdown 在服务端用 comrak + syntect 渲染，标题注入 `md-heading-N` 生成目录，代码块输出 `.code-block[data-language]` 与 `hljs-*` 类名，与 `static/assets/app.js` 的 DOM 契约保持一致。
- 静态资源启动时按文件内容计算 10 位 hash，生成 `/static/assets/<name>.<hash>.<ext>` 并设置 immutable 缓存。
- 编辑器本地预览使用 `static/assets/markdown-it.min.js`；交互脚本为 `api.js`、`app.js`、`editor.js`、`captcha.js`。

## 许可证

[MIT](LICENSE) © 2026 romer12
