use std::collections::HashMap;
use std::net::SocketAddr;

use axum::extract::{ConnectInfo, Path, Query, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use sha2::{Digest, Sha256};

use crate::auth::{client_ip, SessionCtx};
use crate::captcha::CaptchaSolution;
use crate::models::Tag;
use crate::state::{map_db, AppError, AppResult, AppState};
use crate::templates::{self, PageCtx};
use crate::util::{esc, safe_redirect};

const PUBLIC_CACHE: &str = "public, s-maxage=60, stale-while-revalidate=300";
const PRIVATE_CACHE: &str = "private, no-store";

type Qs = HashMap<String, String>;

fn tag_refs(tags: &[Tag]) -> Vec<(String, String)> {
    tags.iter().map(|t| (t.name.clone(), t.slug.clone())).collect()
}

#[allow(clippy::too_many_arguments)]
fn render(
    st: &AppState,
    headers: &HeaderMap,
    ctx: PageCtx<'_>,
    body: String,
    public_cache: bool,
    session: &SessionCtx,
) -> Response {
    let html = templates::layout(&ctx, &body);
    let digest = Sha256::digest(html.as_bytes());
    let etag = format!("\"{}\"", hex::encode(digest)[..16].to_string());
    let not_modified = headers
        .get(IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v == etag);
    let mut resp = if not_modified {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        Html(html).into_response()
    };
    let h = resp.headers_mut();
    h.insert(ETAG, HeaderValue::from_str(&etag).unwrap());
    h.insert(
        CACHE_CONTROL,
        HeaderValue::from_static(if public_cache { PUBLIC_CACHE } else { PRIVATE_CACHE }),
    );
    h.insert("X-Content-Type-Options", HeaderValue::from_static("nosniff"));
    h.insert(
        "Referrer-Policy",
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    h.insert(
        "Content-Security-Policy",
        HeaderValue::from_static(
            "default-src 'self'; img-src 'self' data: https:; style-src 'self' 'unsafe-inline'; script-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'",
        ),
    );
    if session.is_new {
        h.insert(
            SET_COOKIE,
            HeaderValue::from_str(&crate::auth::Security::set_cookie(&session.token, 60 * 60 * 24 * 7, st.config.auth.secure_cookie)).unwrap(),
        );
    }
    resp
}

fn error_response(st: &AppState, headers: &HeaderMap, status: StatusCode, msg: &str, session: &SessionCtx) -> Response {
    let tags = map_db(st.db.all_tags()).unwrap_or_default();
    let canonical = format!("/{}", status.as_str());
    let ctx = PageCtx {
        title: status.as_str(),
        active: "",
        detail: false,
        user: session.user.as_ref(),
        author: None,
        csrf: &session.csrf,
        canonical: &canonical,
        description: msg,
        noindex: true,
        toc: &[],
        scripts: &[],
        main_class: "",
        json_ld: None,
        tag_slugs: &tag_refs(&tags),
        assets: &st.assets.map,
    };
    let mut resp = render(st, headers, ctx, templates::error_body(status.as_u16(), msg), false, session);
    *resp.status_mut() = status;
    resp
}

fn found(target: &str) -> Response {
    let mut resp = Response::new(axum::body::Body::empty());
    *resp.status_mut() = StatusCode::FOUND;
    resp.headers_mut().insert(LOCATION, HeaderValue::from_str(target).unwrap());
    resp
}

fn require_login(session: &SessionCtx, qs: &Qs, current_path: &str) -> Result<(), Response> {
    if session.user.is_some() {
        return Ok(());
    }
    let path = qs.get("redirect").map(String::as_str).unwrap_or(current_path);
    let target = safe_redirect(path, current_path);
    Err(found(&format!("/login?redirect={}", urlencoding::encode(&target))))
}

pub async fn home(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<Qs>,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    let q = qs.get("q").map(String::as_str).unwrap_or("");
    // 首页改为游标分页：SSR 首屏 5 篇，其余由前端懒加载按游标追加
    let (posts, total) = map_db(st.db.list_posts(None, Some(q), None, 1, 5))?;
    let tags = map_db(st.db.all_tags())?;
    let recommend = map_db(st.db.recommend_posts(5))?;
    let config = map_db(st.db.site_config())?;
    let mut body = templates::home_body(&posts, total, q, &PageCtx {
        title: "首页", active: "首页", detail: false, user: session.user.as_ref(), author: None, csrf: &session.csrf,
        canonical: "/", description: "", noindex: false, toc: &[], scripts: &[], main_class: "",
        json_ld: None, tag_slugs: &tag_refs(&tags), assets: &st.assets.map,
    });
    let sidebar = templates::sidebar(
        &PageCtx {
            title: "首页", active: "首页", detail: false, user: session.user.as_ref(), author: None, csrf: &session.csrf,
            canonical: "/", description: "", noindex: false, toc: &[], scripts: &[], main_class: "",
            json_ld: None, tag_slugs: &tag_refs(&tags), assets: &st.assets.map,
        },
        // 首页恢复个人信息卡片（详情页仍不展示）
        &config, &tags, &recommend, false, true, true,
    );
    body.push_str(&sidebar);
    let description = "BlogMe · 内容优先，结构清晰的技术博客";
    let ctx = PageCtx {
        title: "首页", active: "首页", detail: false, user: session.user.as_ref(), author: None, csrf: &session.csrf,
        canonical: "/", description, noindex: false, toc: &[], scripts: &[], main_class: "",
        json_ld: None, tag_slugs: &tag_refs(&tags), assets: &st.assets.map,
    };
    Ok(render(&st, &headers, ctx, body, session.user.is_none(), &session))
}

pub async fn post_detail(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    let Some(post) = map_db(st.db.post_by_slug(&slug, false))? else {
        return Ok(error_response(&st, &headers, StatusCode::NOT_FOUND, "文章不存在或尚未发布", &session));
    };
    let rendered = st.markdown.render(&post.content);
    let comments = map_db(st.db.comments_of(&post.slug))?;
    let (prev, next) = map_db(st.db.neighbors(&post.slug))?;
    let tags = map_db(st.db.all_tags())?;
    let config = map_db(st.db.site_config())?;
    let canonical = format!("/posts/{}", post.slug);
    let mut ctx = PageCtx {
        title: &post.title,
        active: "",
        detail: true,
        user: session.user.as_ref(),
        author: Some(&post.author),
        csrf: &session.csrf,
        canonical: &canonical,
        description: &post.summary,
        noindex: false,
        toc: &rendered.toc,
        scripts: &[],
        main_class: "",
        json_ld: None,
        tag_slugs: &tag_refs(&tags),
        assets: &st.assets.map,
    };
    let mut body = templates::detail_body(&post, &rendered, prev.as_ref(), next.as_ref(), &comments, &ctx);
    body.push_str(&templates::sidebar(&ctx, &config, &tags, &[], true, false, false));
    let ld = templates::blog_posting_json_ld(&post);
    ctx.json_ld = Some(&ld);
    Ok(render(&st, &headers, ctx, body, session.user.is_none(), &session))
}

pub async fn tags_page(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    let tags = map_db(st.db.all_tags())?;
    let mut groups = Vec::new();
    for tag in &tags {
        let (posts, _) = map_db(st.db.list_posts(Some(&tag.name), None, None, 1, 10000))?;
        groups.push((tag.clone(), posts));
    }
    let config = map_db(st.db.site_config())?;
    let refs = tag_refs(&tags);
    let ctx = PageCtx {
        title: "标签", active: "标签", detail: false, user: session.user.as_ref(), author: None, csrf: &session.csrf,
        canonical: "/tags", description: "按标签浏览文章", noindex: false, toc: &[], scripts: &[],
        main_class: "", json_ld: None, tag_slugs: &refs, assets: &st.assets.map,
    };
    let mut body = templates::tags_body(&groups, &ctx);
    body.push_str(&templates::sidebar(&ctx, &config, &tags, &[], false, false, true));
    Ok(render(&st, &headers, ctx, body, session.user.is_none(), &session))
}

pub async fn tag_page(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(qs): Query<Qs>,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    let tags = map_db(st.db.all_tags())?;
    let Some(tag) = tags.iter().find(|t| t.slug == slug).cloned() else {
        return Ok(error_response(&st, &headers, StatusCode::NOT_FOUND, "标签不存在", &session));
    };
    let page = qs.get("page").and_then(|v| v.parse::<i64>().ok()).unwrap_or(1).max(1);
    let (posts, total) = map_db(st.db.list_posts(Some(&tag.name), None, None, page, 10))?;
    let config = map_db(st.db.site_config())?;
    let refs = tag_refs(&tags);
    let title = format!("{} 标签", tag.name);
    let canonical = format!("/tags/{}", tag.slug);
    let description = format!("{} 标签下的文章", tag.name);
    let ctx = PageCtx {
        title: &title, active: "标签", detail: false, user: session.user.as_ref(), author: None, csrf: &session.csrf,
        canonical: &canonical, description: &description, noindex: false,
        toc: &[], scripts: &[], main_class: "", json_ld: None, tag_slugs: &refs, assets: &st.assets.map,
    };
    let mut body = templates::tag_body(&tag, &posts, &ctx);
    body.push_str(&templates::pager(&canonical, page, (total + 9) / 10, ""));
    body.push_str(&templates::sidebar(&ctx, &config, &tags, &[], false, false, true));
    Ok(render(&st, &headers, ctx, body, session.user.is_none(), &session))
}

pub async fn archives_page(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    let groups = map_db(st.db.archives())?;
    let tags = map_db(st.db.all_tags())?;
    let config = map_db(st.db.site_config())?;
    let refs = tag_refs(&tags);
    let ctx = PageCtx {
        title: "归档", active: "归档", detail: false, user: session.user.as_ref(), author: None, csrf: &session.csrf,
        canonical: "/archives", description: "按时间回顾所有文章", noindex: false, toc: &[], scripts: &[],
        main_class: "", json_ld: None, tag_slugs: &refs, assets: &st.assets.map,
    };
    let mut body = templates::archives_body(&groups);
    body.push_str(&templates::sidebar(&ctx, &config, &tags, &[], false, false, true));
    Ok(render(&st, &headers, ctx, body, session.user.is_none(), &session))
}

pub async fn links_page(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    let links = map_db(st.db.links())?;
    let tags = map_db(st.db.all_tags())?;
    let config = map_db(st.db.site_config())?;
    let refs = tag_refs(&tags);
    let ctx = PageCtx {
        title: "友链", active: "友链", detail: false, user: session.user.as_ref(), author: None, csrf: &session.csrf,
        canonical: "/links", description: "一些值得一看的站点", noindex: false, toc: &[], scripts: &[],
        main_class: "", json_ld: None, tag_slugs: &refs, assets: &st.assets.map,
    };
    let mut body = templates::links_body(&links);
    body.push_str(&templates::sidebar(&ctx, &config, &tags, &[], false, false, true));
    Ok(render(&st, &headers, ctx, body, session.user.is_none(), &session))
}

pub async fn about_page(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    let config = map_db(st.db.site_config())?;
    let messages = map_db(st.db.messages())?;
    let rendered = st.markdown.render(&config.about_content);
    let tags = map_db(st.db.all_tags())?;
    let refs = tag_refs(&tags);
    let ctx = PageCtx {
        title: "关于", active: "关于", detail: false, user: session.user.as_ref(), author: None, csrf: &session.csrf,
        canonical: "/about", description: "关于 BlogMe 与作者", noindex: false, toc: &[], scripts: &[],
        main_class: "", json_ld: None, tag_slugs: &refs, assets: &st.assets.map,
    };
    let mut body = templates::about_body(&config, &rendered, &messages, session.user.as_ref());
    body.push_str(&templates::sidebar(&ctx, &config, &tags, &[], false, false, true));
    Ok(render(&st, &headers, ctx, body, session.user.is_none(), &session))
}

/// 个人资料编辑页：仅登录用户可访问，保存后同步影响关于页与作者卡片。
pub async fn profile_page(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<Qs>,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    if let Err(resp) = require_login(&session, &qs, "/profile") {
        return Ok(resp);
    }
    let config = map_db(st.db.site_config())?;
    let tags = map_db(st.db.all_tags())?;
    let ctx = PageCtx {
        title: "个人资料", active: "", detail: false, user: session.user.as_ref(), author: None,
        csrf: &session.csrf, canonical: "/profile", description: "编辑个人资料", noindex: true,
        toc: &[], scripts: &[], main_class: "profile-layout", json_ld: None,
        tag_slugs: &tag_refs(&tags), assets: &st.assets.map,
    };
    Ok(render(&st, &headers, ctx, templates::profile_body(&config), false, &session))
}

async fn auth_page_inner(
    st: AppState,
    headers: HeaderMap,
    mode: &str,
    qs: Qs,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    if session.user.is_some() {
        let target = qs.get("redirect").cloned().unwrap_or_else(|| "/".into());
        return Ok(found(&safe_redirect(&target, "/")));
    }
    if mode == "register" && !st.config.auth.allow_registration {
        return Ok(error_response(&st, &headers, StatusCode::FORBIDDEN, "注册已关闭", &session));
    }
    let tags = map_db(st.db.all_tags())?;
    let title = if mode == "login" { "登录" } else { "注册" };
    let captcha_enabled = st.captcha.enabled();
    let scripts: &[&str] = &[];
    let ctx = PageCtx {
        title, active: title, detail: false, user: None, author: None, csrf: &session.csrf,
        canonical: if mode == "login" { "/login" } else { "/register" },
        description: "登录或注册 BlogMe 账号", noindex: true, toc: &[], scripts,
        main_class: "", json_ld: None, tag_slugs: &tag_refs(&tags), assets: &st.assets.map,
    };
    let redirect = qs.get("redirect").map(String::as_str).unwrap_or("");
    let redirect = safe_redirect(redirect, "/");
    Ok(render(&st, &headers, ctx, templates::auth_body(mode, &session.csrf, &redirect, captcha_enabled, st.config.auth.allow_registration), false, &session))
}

pub async fn login_page(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<Qs>,
) -> AppResult<Response> {
    auth_page_inner(st, headers, "login", qs).await
}

pub async fn register_page(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<Qs>,
) -> AppResult<Response> {
    auth_page_inner(st, headers, "register", qs).await
}

pub async fn write_page(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<Qs>,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    let mut current = "/write".to_string();
    if let Some(id) = qs.get("id") {
        current.push_str(&format!("?id={}", urlencoding::encode(id)));
    }
    if let Err(resp) = require_login(&session, &qs, &current) {
        return Ok(resp);
    }
    let post = match qs.get("id") {
        Some(id) => match map_db(st.db.my_post(&session.user.as_ref().unwrap().id, id))? {
            Some(p) => Some(p),
            None => return Ok(error_response(&st, &headers, StatusCode::NOT_FOUND, "文章不存在或不属于当前账号", &session)),
        },
        None => None,
    };
    let tags = map_db(st.db.all_tags())?;
    let scripts: &[&str] = &["markdown-it.min.js", "editor.js"];
    let ctx = PageCtx {
        title: "写文章", active: "", detail: false, user: session.user.as_ref(), author: None, csrf: &session.csrf,
        canonical: "/write", description: "Markdown 编辑器", noindex: true, toc: &[], scripts,
        main_class: "editor-layout", json_ld: None, tag_slugs: &tag_refs(&tags), assets: &st.assets.map,
    };
    Ok(render(&st, &headers, ctx, templates::write_body(post.as_ref(), &tags), false, &session))
}

pub async fn manage_page(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<Qs>,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    if let Err(resp) = require_login(&session, &qs, "/manage") {
        return Ok(resp);
    }
    let user = session.user.as_ref().unwrap();
    let status = qs.get("status").map(String::as_str).unwrap_or("all");
    let q = qs.get("q").map(String::as_str).unwrap_or("");
    let page = qs.get("page").and_then(|v| v.parse::<i64>().ok()).unwrap_or(1).max(1);
    let (posts, total, all, published, draft) =
        map_db(st.db.my_posts(&user.id, Some(status), Some(q), page, 20))?;
    let tags = map_db(st.db.all_tags())?;
    let scripts: &[&str] = &["markdown-it.min.js", "editor.js"];
    let ctx = PageCtx {
        title: "文章管理", active: "", detail: false, user: Some(user), author: None, csrf: &session.csrf,
        canonical: "/manage", description: "我的文章", noindex: true, toc: &[], scripts,
        main_class: "editor-layout", json_ld: None, tag_slugs: &tag_refs(&tags), assets: &st.assets.map,
    };
    let mut body = templates::manage_body(&posts, (all, published, draft), status);
    if posts.is_empty() && total == 0 {
        body.push_str("<p class=\"manage-empty\">还没有文章，<a href=\"/write\">去写第一篇</a>。</p>");
    }
    Ok(render(&st, &headers, ctx, body, false, &session))
}

pub async fn preview_page(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(qs): Query<Qs>,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    if let Err(resp) = require_login(&session, &qs, &format!("/preview/{}", id)) {
        return Ok(resp);
    }
    let user = session.user.as_ref().unwrap();
    let Some(post) = map_db(st.db.my_post(&user.id, &id))? else {
        return Ok(error_response(&st, &headers, StatusCode::NOT_FOUND, "文章不存在或不属于当前账号", &session));
    };
    let rendered = st.markdown.render(&post.content);
    let tags = map_db(st.db.all_tags())?;
    let scripts: &[&str] = &["markdown-it.min.js", "editor.js"];
    let ctx = PageCtx {
        title: &post.title, active: "", detail: false, user: Some(user), author: None, csrf: &session.csrf,
        canonical: "/manage", description: "文章预览", noindex: true, toc: &[], scripts,
        main_class: "editor-layout view-layout", json_ld: None, tag_slugs: &tag_refs(&tags), assets: &st.assets.map,
    };
    Ok(render(&st, &headers, ctx, templates::preview_body(&post, &rendered), false, &session))
}

/// 无 JS 回退：从表单隐藏字段解析验证码答案。
/// 图形验证码需 JS 交互完成，未提交时按"需开启 JS"处理。
fn form_captcha_check(
    st: &AppState,
    _headers: &HeaderMap,
    form: &HashMap<String, String>,
    ip: &str,
) -> Result<(), String> {
    if !st.captcha.enabled() {
        return Ok(());
    }
    let raw = form.get("captcha_solution").map(String::as_str).unwrap_or("");
    if raw.is_empty() {
        return Err("请开启 JavaScript 以完成图形验证码".into());
    }
    let solution: CaptchaSolution = serde_json::from_str(raw)
        .map_err(|_| "验证码数据无效，请刷新页面重试".to_string())?;
    let pass = st.captcha.verify(&solution, ip)?;
    if !pass {
        return Err("验证码错误或已失效，请重试".into());
    }
    Ok(())
}

/// 登录/注册密码长度上限：防止超长密码拖垮 Argon2（CPU DoS）。
const MAX_PASSWORD_CHARS: usize = 128;

/// 用户不存在时也执行一次 Argon2 校验，抹平时序差（与 api.rs 同款）。
fn timing_equalize(password: &str) {
    use std::sync::OnceLock;
    static DUMMY: OnceLock<String> = OnceLock::new();
    let hash = DUMMY.get_or_init(|| {
        crate::auth::Security::hash_password("timing-equalize-dummy").unwrap_or_default()
    });
    if !hash.is_empty() {
        crate::auth::Security::verify_password(password, hash);
    }
}

pub async fn form_login(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    axum::Form(form): axum::Form<HashMap<String, String>>,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    let csrf = form.get("csrf_token").map(String::as_str);
    if let Err(msg) = st.security.check_csrf(&headers, &session.csrf, csrf) {
        return Ok(error_response(&st, &headers, StatusCode::BAD_REQUEST, msg, &session));
    }
    let ip = client_ip(st.config.server.trust_proxy, &headers, peer.ip());
    if let Err(msg) = form_captcha_check(&st, &headers, &form, &ip) {
        return Ok(error_response(&st, &headers, StatusCode::BAD_REQUEST, &msg, &session));
    }
    let account = form.get("account").map(String::as_str).unwrap_or("");
    let password = form.get("password").map(String::as_str).unwrap_or("");
    if !st.security.rate_limit(&format!("login:{}:{}", ip, account), 5) {
        return Ok(error_response(&st, &headers, StatusCode::TOO_MANY_REQUESTS, "尝试次数过多，请稍后再试", &session));
    }
    if password.chars().count() > MAX_PASSWORD_CHARS {
        return Ok(error_response(&st, &headers, StatusCode::UNAUTHORIZED, "账号或密码错误", &session));
    }
    let Some((user, hash)) = map_db(st.db.user_by_account(account))? else {
        timing_equalize(password);
        return Ok(error_response(&st, &headers, StatusCode::UNAUTHORIZED, "账号或密码错误", &session));
    };
    if !crate::auth::Security::verify_password(password, &hash) {
        return Ok(error_response(&st, &headers, StatusCode::UNAUTHORIZED, "账号或密码错误", &session));
    }
    let (token, _) = map_db(st.security.login_session(Some(&session.token), &user.id))?;
    let target = safe_redirect(form.get("redirect").map(String::as_str).unwrap_or(""), "/");
    let mut resp = found(&target);
    resp.headers_mut().insert(SET_COOKIE, HeaderValue::from_str(&crate::auth::Security::set_cookie(&token, 60 * 60 * 24 * 7, st.config.auth.secure_cookie)).unwrap());
    Ok(resp)
}

pub async fn form_register(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    axum::Form(form): axum::Form<HashMap<String, String>>,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    let csrf = form.get("csrf_token").map(String::as_str);
    if !st.config.auth.allow_registration {
        return Ok(error_response(&st, &headers, StatusCode::FORBIDDEN, "注册已关闭", &session));
    }
    if let Err(msg) = st.security.check_csrf(&headers, &session.csrf, csrf) {
        return Ok(error_response(&st, &headers, StatusCode::BAD_REQUEST, msg, &session));
    }
    let ip = client_ip(st.config.server.trust_proxy, &headers, peer.ip());
    if !st.security.rate_limit(&format!("register:{}", ip), 3) {
        return Ok(error_response(&st, &headers, StatusCode::TOO_MANY_REQUESTS, "注册尝试过于频繁，请稍后再试", &session));
    }
    if let Err(msg) = form_captcha_check(&st, &headers, &form, &ip) {
        return Ok(error_response(&st, &headers, StatusCode::BAD_REQUEST, &msg, &session));
    }
    let nickname = form.get("nickname").map(String::as_str).unwrap_or("").trim();
    let email = form.get("email").map(String::as_str).unwrap_or("").trim();
    let password = form.get("password").map(String::as_str).unwrap_or("");
    let password2 = form.get("password2").map(String::as_str).unwrap_or("");
    let validation = if nickname.is_empty() || nickname.chars().count() > 32 {
        Some("昵称必须为 1-32 个字符")
    } else if !email.contains('@') || !email.contains('.') {
        Some("邮箱格式不正确")
    } else if password.chars().count() < 6 {
        Some("密码至少 6 位")
    } else if password.chars().count() > MAX_PASSWORD_CHARS {
        Some("密码过长")
    } else if password != password2 {
        Some("两次密码不一致")
    } else {
        None
    };
    if let Some(msg) = validation {
        return Ok(error_response(&st, &headers, StatusCode::UNPROCESSABLE_ENTITY, msg, &session));
    }
    if st.db.user_by_account(email).ok().flatten().is_some() || st.db.user_by_account(nickname).ok().flatten().is_some() {
        return Ok(error_response(&st, &headers, StatusCode::CONFLICT, "昵称或邮箱已被注册", &session));
    }
    let hash = match crate::auth::Security::hash_password(password) {
        Ok(h) => h,
        Err(e) => return Ok(error_response(&st, &headers, StatusCode::INTERNAL_SERVER_ERROR, &e.to_string(), &session)),
    };
    let user = match map_db(st.db.create_user(nickname, email, &hash)) {
        Ok(u) => u,
        Err(err) => return Err(err),
    };
    let (token, _) = map_db(st.security.login_session(Some(&session.token), &user.id))?;
    let mut resp = found("/");
    resp.headers_mut().insert(SET_COOKIE, HeaderValue::from_str(&crate::auth::Security::set_cookie(&token, 60 * 60 * 24 * 7, st.config.auth.secure_cookie)).unwrap());
    Ok(resp)
}

pub async fn not_found(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let session = map_db(st.security.ensure_session(&headers))?;
    Ok(error_response(&st, &headers, StatusCode::NOT_FOUND, "页面不存在", &session))
}

fn is_legacy_path(path: &str) -> bool {
    path.ends_with(".html")
        && (path.starts_with("/post-")
            || path.starts_with("/tag-")
            || matches!(
                path.trim_start_matches('/').trim_end_matches(".html"),
                "index" | "login" | "register" | "write" | "manage" | "tags" | "archives" | "links" | "about" | "post"
            ))
}

pub async fn fallback(State(st): State<AppState>, headers: HeaderMap, uri: axum::extract::OriginalUri) -> AppResult<Response> {
    if is_legacy_path(uri.0.path()) {
        return Ok(legacy_redirect(uri).await);
    }
    not_found(State(st), headers).await
}

fn moved_permanently(target: &str) -> Response {
    let mut resp = Response::new(axum::body::Body::empty());
    *resp.status_mut() = StatusCode::MOVED_PERMANENTLY;
    resp.headers_mut().insert(LOCATION, HeaderValue::from_str(target).unwrap());
    resp
}

pub async fn legacy_redirect(uri: axum::extract::OriginalUri) -> Response {
    let path = uri.0.path();
    let target = if let Some(rest) = path.strip_prefix("/post-").and_then(|s| s.strip_suffix(".html")) {
        format!("/posts/{}", urlencoding::encode(rest))
    } else if let Some(rest) = path.strip_prefix("/tag-").and_then(|s| s.strip_suffix(".html")) {
        format!("/tags/{}", urlencoding::encode(rest))
    } else {
        let name = path.trim_start_matches('/').trim_end_matches(".html");
        match name {
            "index" => "/".into(),
            "login" | "register" | "write" | "manage" | "tags" | "archives" | "links" | "about" => format!("/{}", name),
            "post" => "/manage".into(),
            _ => return moved_permanently("/"),
        }
    };
    moved_permanently(&target)
}

pub async fn static_file(
    State(st): State<AppState>,
    Path(path): Path<String>,
) -> AppResult<Response> {
    let Some((bytes, mime, immutable)) = st.assets.serve(&path) else {
        return Err(AppError::not_found());
    };
    let mut resp = Response::new(axum::body::Body::from(bytes));
    resp.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_str(mime).unwrap());
    resp.headers_mut().insert(
        CACHE_CONTROL,
        HeaderValue::from_static(if immutable {
            "public, max-age=31536000, immutable"
        } else {
            "public, max-age=3600"
        }),
    );
    Ok(resp)
}

pub async fn sitemap(State(st): State<AppState>) -> AppResult<Response> {
    let (posts, _) = map_db(st.db.list_posts(None, None, None, 1, 10000))?;
    let tags = map_db(st.db.all_tags())?;
    let mut urls = vec!["/".to_string(), "/tags".into(), "/archives".into(), "/links".into(), "/about".into()];
    urls.extend(tags.iter().map(|t| format!("/tags/{}", t.slug)));
    urls.extend(posts.iter().map(|p| format!("/posts/{}", p.slug)));
    let body = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{}</urlset>",
        urls.iter().map(|u| format!("<url><loc>{}</loc></url>", esc(u))).collect::<String>()
    );
    Ok(([(CONTENT_TYPE, "application/xml; charset=utf-8")], body).into_response())
}

pub async fn rss(State(st): State<AppState>) -> AppResult<Response> {
    let (posts, _) = map_db(st.db.list_posts(None, None, None, 1, 20))?;
    let items = posts.iter().map(|p| format!(
        "<item><title>{}</title><link>/posts/{}</link><description>{}</description><pubDate>{}</pubDate></item>",
        esc(&p.title), esc(&p.slug), esc(&p.summary), p.published_at.as_deref().unwrap_or("")
    )).collect::<String>();
    let body = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><rss version=\"2.0\"><channel><title>BlogMe</title><link>/</link><description>内容优先，结构清晰</description>{}</channel></rss>", items);
    Ok(([(CONTENT_TYPE, "application/xml; charset=utf-8")], body).into_response())
}

pub async fn robots() -> Response {
    (
        [(CONTENT_TYPE, "text/plain; charset=utf-8")],
        "User-agent: *\nAllow: /\nDisallow: /write\nDisallow: /manage\nDisallow: /preview\nDisallow: /login\nDisallow: /register\nDisallow: /api/\n# 根目录工程文件：防止 README、构建配置等被爬取\nDisallow: /README.md\nDisallow: /*.md\nDisallow: /*.yml\nDisallow: /*.yaml\nDisallow: /*.toml\nDisallow: /*.json\nDisallow: /*.lock\nDisallow: /*.log\nDisallow: /*.sqlite3\nDisallow: /Cargo*\nDisallow: /target/\nDisallow: /.static-cache/\nDisallow: /temp/\nSitemap: /sitemap.xml\n",
    )
        .into_response()
}

pub async fn healthz() -> &'static str {
    "ok"
}

pub async fn readyz(State(st): State<AppState>) -> AppResult<&'static str> {
    map_db(st.db.site_config())?;
    Ok("ready")
}
