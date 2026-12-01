mod api;
mod auth;
mod captcha;
mod config;
mod db;
mod seed_data;
mod markdown;
mod models;
mod pages;
mod state;
mod static_files;
mod templates;
mod util;

use std::path::PathBuf;
use std::sync::Arc;

use axum::routing::{get, patch, post};
use axum::Router;

use auth::Security;
use captcha::BehaviorCaptcha;
use config::Config;
use db::Db;
use markdown::Markdown;
use state::AppState;
use static_files::Assets;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let root = resolve_root();
    println!("运行目录: {}", root.display());

    // 配置加载优先级：BLOGME_CONFIG 环境变量 > root/config.toml
    // > root/config.prod.toml > 编译期内嵌的生产配置（单二进制部署）。
    let mut config = match std::env::var("BLOGME_CONFIG").ok() {
        Some(p) => Config::load(&PathBuf::from(p))?,
        None => {
            let path = root.join("config.toml");
            if path.exists() {
                Config::load(&path)?
            } else {
                let prod = root.join("config.prod.toml");
                if prod.exists() {
                    Config::load(&prod)?
                } else {
                    println!("未找到 config.toml，使用内嵌生产配置");
                    Config::parse(include_str!("../config.prod.toml"))?
                }
            }
        }
    };

    // 托管面板 / 容器平台通常只分配一个端口并通过环境变量注入，
    // 优先级：BLOGME_PORT > PORT > SERVER_PORT（Pterodactyl 风格）。
    for key in ["BLOGME_PORT", "PORT", "SERVER_PORT"] {
        if let Ok(v) = std::env::var(key) {
            if let Ok(port) = v.trim().parse::<u16>() {
                if config.server.port != port {
                    println!("端口被环境变量 {} 覆盖为 {}", key, port);
                }
                config.server.port = port;
                break;
            }
        }
    }
    if let Ok(host) = std::env::var("BLOGME_HOST") {
        config.server.host = host.trim().to_string();
    }
    let config = Arc::new(config);

    let db = Arc::new(Db::open(root.join("blogme.sqlite3"))?);
    db.delete_expired_sessions()?;
    let assets = Arc::new(Assets::load(&root)?);
    let state = AppState {
        db: db.clone(),
        security: Arc::new(Security::new(db)),
        markdown: Arc::new(Markdown::new()),
        assets,
        captcha: Arc::new(BehaviorCaptcha::new(&config.captcha)?),
        config: config.clone(),
    };

    let api_router = Router::new()
        .route("/posts", get(api::posts))
        .route("/posts/page", get(api::posts_page))
        .route("/posts/recommend", get(api::recommend))
        .route("/posts/{slug}", get(api::post_detail))
        .route("/posts/{slug}/comments", get(api::comments).post(api::post_comment))
        .route("/posts/{slug}/view", post(api::record_view))
        .route("/comments/{id}/like", post(api::like_comment))
        .route("/tags", get(api::tags))
        .route("/archives", get(api::archives))
        .route("/friend-links", get(api::links))
        .route("/site/config", get(api::site_config))
        .route("/captcha/challenge", get(api::captcha_challenge))
        .route("/captcha/verify", post(api::captcha_verify))
        .route("/messages", get(api::messages).post(api::post_message))
        .route("/auth/register", post(api::register))
        .route("/auth/login", post(api::login))
        .route("/auth/logout", post(api::logout))
        .route("/auth/me", get(api::me))
        .route("/me/profile", get(api::get_profile).put(api::save_profile))
        .route("/me/posts", get(api::me_posts).post(api::create_post))
        .route("/me/posts/{id}", get(api::me_post).put(api::update_post).delete(api::delete_post))
        .route("/me/posts/{id}/status", patch(api::set_status))
        .route("/markdown/preview", post(api::markdown_preview))
        .with_state(state.clone());

    let app = Router::new()
        .route("/", get(pages::home))
        .route("/posts/{slug}", get(pages::post_detail))
        .route("/tags", get(pages::tags_page))
        .route("/tags/{slug}", get(pages::tag_page))
        .route("/archives", get(pages::archives_page))
        .route("/links", get(pages::links_page))
        .route("/about", get(pages::about_page))
        .route("/login", get(pages::login_page).post(pages::form_login))
        .route("/register", get(pages::register_page).post(pages::form_register))
        .route("/write", get(pages::write_page))
        .route("/manage", get(pages::manage_page))
        .route("/profile", get(pages::profile_page))
        .route("/preview/{id}", get(pages::preview_page))
        .route("/static/{*path}", get(pages::static_file))
        .route("/sitemap.xml", get(pages::sitemap))
        .route("/rss.xml", get(pages::rss))
        .route("/robots.txt", get(pages::robots))
        .route("/healthz", get(pages::healthz))
        .route("/readyz", get(pages::readyz))
        .nest("/api/v1", api_router)
        .fallback(pages::fallback)
        .with_state(state);

    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("BlogMe SSR 已启动：http://localhost:{}", config.server.port);
    // into_make_service_with_connect_info：让处理器获取真实对端地址，
    // 限流/验证码身份默认使用它（不可伪造），trust_proxy=true 时才改用 XFF。
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;
    Ok(())
}

/// 运行目录探测：
/// 1. 环境变量 BLOGME_ROOT（服务器 systemd 部署）；
/// 2. 可执行文件目录若带 config.toml 或 static/（绿色部署）；
/// 3. 编译时项目目录（本地开发）；
/// 4. 以上都不满足时用可执行文件目录（服务器裸跑单二进制，数据库等落在旁边）。
fn resolve_root() -> PathBuf {
    if let Ok(p) = std::env::var("BLOGME_ROOT") {
        return PathBuf::from(p);
    }
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    if let Some(dir) = &exe_dir {
        if dir.join("config.toml").is_file() || dir.join("static/assets").is_dir() {
            return dir.clone();
        }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if manifest.is_dir() {
        return manifest;
    }
    exe_dir.unwrap_or(manifest)
}
