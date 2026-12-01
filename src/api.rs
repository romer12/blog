use std::collections::HashMap;
use std::net::SocketAddr;

use axum::extract::{ConnectInfo, Path, Query, State};
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, HeaderValue};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::auth::{client_ip, SessionCtx};
use crate::captcha::CaptchaSolution;
use crate::models::{Post, PostInput};
use crate::state::{map_db, AppError, AppResult, AppState};
use crate::util::ok;

type Qs = HashMap<String, String>;

fn page_num(qs: &Qs) -> i64 {
    qs.get("page").and_then(|v| v.parse().ok()).unwrap_or(1).max(1)
}

fn page_size(qs: &Qs) -> i64 {
    qs.get("pageSize").and_then(|v| v.parse().ok()).unwrap_or(10).clamp(1, 100)
}

fn post_json(p: &Post, include_content: bool) -> Value {
    let mut v = json!({
        "id": p.id,
        "slug": p.slug,
        "title": p.title,
        "summary": p.summary,
        "contentHtml": null,
        "author": { "id": p.author.id, "nickname": p.author.nickname, "avatar": p.author.avatar },
        "tags": p.tags,
        "status": p.status,
        "views": p.views,
        "publishedAt": p.published_at,
        "createdAt": p.created_at,
        "updatedAt": p.updated_at,
        "colors": p.colors,
    });
    if include_content {
        v["content"] = json!(p.content);
    }
    v
}

fn require_session(st: &AppState, headers: &HeaderMap) -> AppResult<SessionCtx> {
    let token = crate::auth::Security::cookie_value(headers, "blogme_sid")
        .ok_or_else(|| AppError::unauthorized())?;
    let csrf = map_db(st.db.session_csrf(&token))?.ok_or_else(|| AppError::unauthorized())?;
    let user = map_db(st.db.session_user(&token))?;
    Ok(SessionCtx { token, csrf, user, is_new: false })
}

fn require_user(session: &SessionCtx) -> AppResult<&crate::models::User> {
    session.user.as_ref().ok_or_else(|| AppError::unauthorized())
}

fn enforce_write(st: &AppState, headers: &HeaderMap, session: &SessionCtx, form_csrf: Option<&str>) -> AppResult<()> {
    st.security
        .check_write(headers, &session.csrf, form_csrf)
        .map_err(|e| AppError::bad_request(e))
}

fn validate_input(input: &PostInput) -> Result<(), String> {
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > 120 {
        return Err("标题必须为 1-120 个字符".into());
    }
    if input.summary.chars().count() > 200 {
        return Err("摘要不能超过 200 字".into());
    }
    if input.content.len() > 200 * 1024 {
        return Err("正文不能超过 200 KB".into());
    }
    if input.status == "published" && input.content.trim().is_empty() {
        return Err("发布时正文不能为空".into());
    }
    if input.status != "draft" && input.status != "published" {
        return Err("文章状态不合法".into());
    }
    if input.tags.len() > 8 {
        return Err("最多 8 个标签".into());
    }
    if input.tags.iter().any(|t| t.trim().is_empty() || t.chars().count() > 20) {
        return Err("标签不能为空且不能超过 20 字".into());
    }
    Ok(())
}

fn clean_input(mut input: PostInput) -> PostInput {
    input.title = input.title.trim().to_string();
    input.summary = input.summary.trim().to_string();
    let mut seen: Vec<String> = Vec::new();
    let mut tags: Vec<String> = Vec::new();
    for tag in input.tags {
        let tag = tag.trim().to_string();
        if !tag.is_empty() && !seen.contains(&tag) {
            seen.push(tag.clone());
            tags.push(tag);
        }
    }
    input.tags = tags.into_iter().take(8).collect();
    input
}

// ---------- 公开读接口 ----------

pub async fn posts(State(st): State<AppState>, Query(qs): Query<Qs>) -> AppResult<Json<Value>> {
    let year = qs.get("year").and_then(|v| v.parse().ok());
    let (list, total) = map_db(st.db.list_posts(
        qs.get("tag").map(String::as_str),
        qs.get("q").map(String::as_str),
        year,
        page_num(&qs),
        page_size(&qs),
    ))?;
    Ok(Json(ok(json!({
        "list": list.iter().map(|p| post_json(p, false)).collect::<Vec<_>>(),
        "total": total, "page": page_num(&qs), "pageSize": page_size(&qs)
    }))))
}

// ---------- 游标分页（首页懒加载） ----------

/// 游标格式：`{published_at}|{id}`，不透明字符串，由上一页最后一条生成。
fn cursor_encode(published_at: &str, id: &str) -> String {
    format!("{}|{}", published_at, id)
}

fn cursor_decode(c: &str) -> Option<(String, String)> {
    let (pub_at, id) = c.split_once('|')?;
    if pub_at.is_empty() || id.is_empty() {
        return None;
    }
    Some((pub_at.to_string(), id.to_string()))
}

/// `GET /api/v1/posts/page?cursor=&q=&limit=4`
/// 返回下一页文章：JSON 数据 + 服务端渲染好的卡片 HTML（前端直接 append）。
pub async fn posts_page(State(st): State<AppState>, Query(qs): Query<Qs>) -> AppResult<Json<Value>> {
    let limit = qs.get("limit").and_then(|v| v.parse::<i64>().ok()).unwrap_or(5).clamp(1, 50);
    let q = qs.get("q").map(String::as_str);
    let (before_pub, before_id) = qs
        .get("cursor")
        .and_then(|c| cursor_decode(c))
        .map(|(p, i)| (Some(p), Some(i)))
        .unwrap_or((None, None));
    let (list, has_more) = map_db(st.db.list_posts_cursor(q, before_pub.as_deref(), before_id.as_deref(), limit))?;
    let next_cursor = list
        .last()
        .map(|p| cursor_encode(p.published_at.as_deref().unwrap_or(""), &p.id));

    // 用与首页一致的模板渲染卡片 HTML，保证追加的内容与 SSR 首屏完全一致
    let tags = map_db(st.db.all_tags())?;
    let tag_refs: Vec<(String, String)> = tags.iter().map(|t| (t.name.clone(), t.slug.clone())).collect();
    let ctx = crate::templates::PageCtx {
        title: "", active: "", detail: false, user: None, author: None, csrf: "",
        canonical: "/", description: "", noindex: false, toc: &[], scripts: &[],
        main_class: "", json_ld: None, tag_slugs: &tag_refs, assets: &st.assets.map,
    };
    let html = list.iter().map(|p| crate::templates::post_card(p, &ctx)).collect::<String>();

    Ok(Json(ok(json!({
        "list": list.iter().map(|p| post_json(p, false)).collect::<Vec<_>>(),
        "html": html,
        "nextCursor": next_cursor,
        "hasMore": has_more
    }))))
}

pub async fn post_detail(State(st): State<AppState>, Path(slug): Path<String>) -> AppResult<Json<Value>> {
    let Some(post) = map_db(st.db.post_by_slug(&slug, false))? else {
        return Err(AppError::not_found());
    };
    let (prev, next) = map_db(st.db.neighbors(&slug))?;
    Ok(Json(ok(json!({
        "post": post_json(&post, true),
        "prev": prev.as_ref().map(|p| json!({ "slug": p.slug, "title": p.title })),
        "next": next.as_ref().map(|p| json!({ "slug": p.slug, "title": p.title }))
    }))))
}

pub async fn recommend(State(st): State<AppState>, Query(qs): Query<Qs>) -> AppResult<Json<Value>> {
    let limit = qs.get("limit").and_then(|v| v.parse().ok()).unwrap_or(5).clamp(1, 50);
    let list = map_db(st.db.recommend_posts(limit))?;
    Ok(Json(ok(json!(list.iter().map(|p| post_json(p, false)).collect::<Vec<_>>()))))
}

pub async fn tags(State(st): State<AppState>) -> AppResult<Json<Value>> {
    let list = map_db(st.db.all_tags())?;
    Ok(Json(ok(json!(list))))
}

pub async fn archives(State(st): State<AppState>) -> AppResult<Json<Value>> {
    let groups = map_db(st.db.archives())?;
    let data = groups.iter().map(|(year, posts)| {
        json!({ "year": year, "count": posts.len(), "list": posts.iter().map(|p| post_json(p, false)).collect::<Vec<_>>() })
    }).collect::<Vec<_>>();
    Ok(Json(ok(json!(data))))
}

pub async fn links(State(st): State<AppState>) -> AppResult<Json<Value>> {
    Ok(Json(ok(json!(map_db(st.db.links())?))))
}

pub async fn site_config(State(st): State<AppState>) -> AppResult<Json<Value>> {
    let config = map_db(st.db.site_config())?;
    Ok(Json(ok(json!({
        "siteName": config.site_name,
        "aboutContent": config.about_content,
        "author": config.author,
        "contact": config.contact,
        "githubUrl": config.github_url
    }))))
}

/// 供其他模块复用：签发图形验证码挑战（点选/滑块）。
pub async fn captcha_challenge(State(st): State<AppState>) -> AppResult<Json<Value>> {
    let result = map_db(st.captcha.issue())?;
    Ok(Json(ok(json!(result))))
}

/// 供其他模块复用：独立校验验证码答案（key + answer）。
pub async fn captcha_verify(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(solution): Json<CaptchaSolution>,
) -> AppResult<Json<Value>> {
    let pass = st.captcha.verify(&solution, &client_ip(st.config.server.trust_proxy, &headers, peer.ip())).map_err(|e| AppError::bad_request(&e))?;
    Ok(Json(ok(json!({ "pass": pass }))))
}

fn comments_json(list: &[crate::models::Comment]) -> Vec<Value> {
    list.iter().map(|c| json!({
        "id": c.id, "authorName": c.author_name, "avatar": crate::util::avatar_color(&c.author_name),
        "content": c.content, "likes": c.likes, "createdAt": c.created_at,
        "replies": comments_json(&c.replies)
    })).collect()
}

pub async fn comments(State(st): State<AppState>, Path(slug): Path<String>) -> AppResult<Json<Value>> {
    let list = map_db(st.db.comments_of(&slug))?;
    let total = crate::templates::count_comments(&list);
    Ok(Json(ok(json!({ "list": comments_json(&list), "total": total }))))
}

pub async fn messages(State(st): State<AppState>) -> AppResult<Json<Value>> {
    let list = map_db(st.db.messages())?;
    Ok(Json(ok(json!(comments_json(&list)))))
}

// ---------- 公开写接口 ----------

#[derive(Deserialize)]
pub struct ViewBody {
    #[serde(default)]
    csrf_token: Option<String>,
}

pub async fn record_view(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(body): Json<ViewBody>,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    enforce_write(&st, &headers, &session, body.csrf_token.as_deref())?;
    let key = format!("{}:{}", client_ip(st.config.server.trust_proxy, &headers, peer.ip()), slug);
    if st.security.mark_view(&key) {
        map_db(st.db.bump_view(&slug))?;
    }
    Ok(Json(ok(json!({}))))
}

#[derive(Deserialize)]
pub struct CommentBody {
    content: String,
    #[serde(default)]
    nickname: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    website: String,
    #[serde(default)]
    parent_id: String,
    #[serde(default)]
    csrf_token: Option<String>,
}

pub async fn post_comment(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(body): Json<CommentBody>,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    enforce_write(&st, &headers, &session, body.csrf_token.as_deref())?;
    if !st.security.rate_limit(&format!("comment:{}", client_ip(st.config.server.trust_proxy, &headers, peer.ip())), 10) {
        return Err(AppError::bad_request("评论太频繁，请稍后再试"));
    }
    if map_db(st.db.post_by_slug(&slug, false))?.is_none() {
        return Err(AppError::not_found());
    }
    let content = body.content.trim();
    if content.is_empty() || content.chars().count() > 2000 {
        return Err(AppError::bad_request("评论内容需为 1-2000 字"));
    }
    let (name, mail, site) = match &session.user {
        Some(user) => (user.nickname.clone(), user.email.clone(), String::new()),
        None => {
            if body.nickname.trim().is_empty() || !body.email.contains('@') {
                return Err(AppError::bad_request("请填写昵称和有效邮箱"));
            }
            (body.nickname.trim().to_string(), body.email.trim().to_string(), body.website.trim().to_string())
        }
    };
    let comment = map_db(st.db.add_comment(&slug, &body.parent_id, &name, &mail, &site, content))?;
    Ok(Json(ok(json!(comments_json(&[comment])[0]))))
}

pub async fn like_comment(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<ViewBody>,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    enforce_write(&st, &headers, &session, body.csrf_token.as_deref())?;
    if !st.security.mark_view(&format!("like:{}:{}", client_ip(st.config.server.trust_proxy, &headers, peer.ip()), id)) {
        return Ok(Json(ok(json!({ "likes": map_db(st.db.comment_likes(&id))?.unwrap_or(0) }))));
    }
    let likes = map_db(st.db.like_comment(&id))?.ok_or_else(AppError::not_found)?;
    Ok(Json(ok(json!({ "likes": likes }))))
}

#[derive(Deserialize)]
pub struct MessageBody {
    content: String,
    #[serde(default)]
    nickname: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    csrf_token: Option<String>,
}

pub async fn post_message(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<MessageBody>,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    enforce_write(&st, &headers, &session, body.csrf_token.as_deref())?;
    if !st.security.rate_limit(&format!("message:{}", client_ip(st.config.server.trust_proxy, &headers, peer.ip())), 5) {
        return Err(AppError::bad_request("留言太频繁，请稍后再试"));
    }
    let (name, mail) = match &session.user {
        Some(user) => (user.nickname.clone(), user.email.clone()),
        None => (body.nickname.trim().to_string(), body.email.trim().to_string()),
    };
    if name.is_empty() || body.content.trim().is_empty() {
        return Err(AppError::bad_request("请填写昵称与留言内容"));
    }
    if body.content.trim().chars().count() > 2000 {
        return Err(AppError::bad_request("留言内容需为 1-2000 字"));
    }
    map_db(st.db.add_message(&name, &mail, body.content.trim()))?;
    Ok(Json(ok(json!({}))))
}

// ---------- 认证 ----------

#[derive(Deserialize)]
pub struct RegisterBody {
    nickname: String,
    email: String,
    password: String,
    #[serde(default)]
    captcha: Option<CaptchaSolution>,
}

/// 登录/注册密码长度上限：防止超长密码拖垮 Argon2（CPU DoS）。
const MAX_PASSWORD_CHARS: usize = 128;

/// 用户不存在时也执行一次 Argon2 校验，抹平时序差，防止通过响应时间枚举有效账号。
fn timing_equalize(password: &str) -> bool {
    use std::sync::OnceLock;
    static DUMMY: OnceLock<String> = OnceLock::new();
    let hash = DUMMY.get_or_init(|| {
        crate::auth::Security::hash_password("timing-equalize-dummy").unwrap_or_default()
    });
    !hash.is_empty() && crate::auth::Security::verify_password(password, hash)
}

/// 业务接口里的验证码二次校验：启用时必须提交正确答案。
fn check_captcha(st: &AppState, _headers: &HeaderMap, solution: Option<&CaptchaSolution>, ip: &str) -> AppResult<()> {
    if !st.captcha.enabled() {
        return Ok(());
    }
    let Some(solution) = solution else {
        return Err(AppError::bad_request("请完成图形验证码"));
    };
    let pass = st.captcha.verify(solution, ip).map_err(|e| AppError::bad_request(&e))?;
    if !pass {
        return Err(AppError::bad_request("验证码错误或已失效，请重试"));
    }
    Ok(())
}

pub async fn register(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<RegisterBody>,
) -> AppResult<Response> {
    if !st.config.auth.allow_registration {
        return Err(AppError::forbidden("注册已关闭"));
    }
    let session = require_session(&st, &headers)?;
    enforce_write(&st, &headers, &session, None)?;
    let ip = client_ip(st.config.server.trust_proxy, &headers, peer.ip());
    if !st.security.rate_limit(&format!("register:{}", ip), 3) {
        return Err(AppError::bad_request("注册尝试过于频繁，请稍后再试"));
    }
    check_captcha(&st, &headers, body.captcha.as_ref(), &ip)?;
    let nickname = body.nickname.trim();
    let email = body.email.trim();
    if nickname.is_empty() || nickname.chars().count() > 32 {
        return Err(AppError::bad_request("昵称必须为 1-32 个字符"));
    }
    if !email.contains('@') || !email.contains('.') {
        return Err(AppError::bad_request("邮箱格式不正确"));
    }
    if body.password.chars().count() < 6 {
        return Err(AppError::bad_request("密码至少 6 位"));
    }
    if body.password.chars().count() > MAX_PASSWORD_CHARS {
        return Err(AppError::bad_request("密码过长"));
    }
    if st.db.user_by_account(nickname).ok().flatten().is_some()
        || st.db.user_by_account(email).ok().flatten().is_some()
    {
        return Err(AppError::conflict("昵称或邮箱已被注册"));
    }
    let hash = crate::auth::Security::hash_password(&body.password)
        .map_err(|e| AppError::internal(&e.to_string()))?;
    let user = map_db(st.db.create_user(nickname, email, &hash))?;
    let (token, csrf) = map_db(st.security.login_session(Some(&session.token), &user.id))?;
    let mut resp = Json(ok(json!({ "user": user }))).into_response();
    resp.headers_mut().insert(SET_COOKIE, HeaderValue::from_str(&crate::auth::Security::set_cookie(&token, 604800, st.config.auth.secure_cookie)).unwrap());
    resp.headers_mut().insert("X-CSRF-Token", HeaderValue::from_str(&csrf).unwrap());
    Ok(resp)
}

#[derive(Deserialize)]
pub struct LoginBody {
    account: String,
    password: String,
    #[serde(default)]
    captcha: Option<CaptchaSolution>,
}

pub async fn login(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<LoginBody>,
) -> AppResult<Response> {
    let session = require_session(&st, &headers)?;
    enforce_write(&st, &headers, &session, None)?;
    let ip = client_ip(st.config.server.trust_proxy, &headers, peer.ip());
    check_captcha(&st, &headers, body.captcha.as_ref(), &ip)?;
    let account = body.account.trim();
    if !st.security.rate_limit(&format!("login:{}:{}", ip, account), 5) {
        return Err(AppError::bad_request("尝试次数过多，请稍后再试"));
    }
    if body.password.chars().count() > MAX_PASSWORD_CHARS {
        return Err(AppError::unauthorized_with_message("账号或密码错误"));
    }
    let Some((user, hash)) = map_db(st.db.user_by_account(account))? else {
        timing_equalize(&body.password);
        return Err(AppError::unauthorized_with_message("账号或密码错误"));
    };
    if !crate::auth::Security::verify_password(&body.password, &hash) {
        return Err(AppError::unauthorized_with_message("账号或密码错误"));
    }
    let (token, csrf) = map_db(st.security.login_session(Some(&session.token), &user.id))?;
    let mut resp = Json(ok(json!({ "user": user }))).into_response();
    resp.headers_mut().insert(SET_COOKIE, HeaderValue::from_str(&crate::auth::Security::set_cookie(&token, 604800, st.config.auth.secure_cookie)).unwrap());
    resp.headers_mut().insert("X-CSRF-Token", HeaderValue::from_str(&csrf).unwrap());
    Ok(resp)
}

pub async fn logout(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ViewBody>,
) -> AppResult<Response> {
    let session = require_session(&st, &headers)?;
    enforce_write(&st, &headers, &session, body.csrf_token.as_deref())?;
    map_db(st.security.logout(&session.token))?;
    let mut resp = Json(ok(json!({}))).into_response();
    resp.headers_mut().insert(SET_COOKIE, HeaderValue::from_str(&crate::auth::Security::clear_cookie()).unwrap());
    Ok(resp)
}

pub async fn me(State(st): State<AppState>, headers: HeaderMap) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    let user = require_user(&session)?;
    Ok(Json(ok(json!({ "user": user }))))
}

// ---------- 个人资料 ----------

#[derive(Deserialize)]
pub struct ProfileBody {
    #[serde(default)]
    nickname: String,
    #[serde(default)]
    contact: String,
    #[serde(default, rename = "githubUrl")]
    github_url: String,
    #[serde(default, rename = "aboutContent")]
    about_content: String,
}

fn validate_profile(b: &ProfileBody) -> Result<(), String> {
    let nickname = b.nickname.trim();
    if nickname.is_empty() || nickname.chars().count() > 40 {
        return Err("显示昵称需为 1-40 个字符".into());
    }
    if b.contact.chars().count() > 100 {
        return Err("联系方式不能超过 100 字".into());
    }
    let gh = b.github_url.trim();
    if gh.chars().count() > 200 {
        return Err("GitHub 地址不能超过 200 字".into());
    }
    // 只允许 http(s)，避免 javascript:/data: 等被写成链接。
    if !gh.is_empty() && !(gh.starts_with("https://") || gh.starts_with("http://")) {
        return Err("GitHub 地址需以 http:// 或 https:// 开头".into());
    }
    if gh.chars().any(|c| c.is_whitespace() || c == '"' || c == '\'') {
        return Err("GitHub 地址不能包含空白或引号".into());
    }
    if b.about_content.len() > 100 * 1024 {
        return Err("个人介绍不能超过 100 KB".into());
    }
    Ok(())
}

/// 读取当前个人资料（需登录）。
pub async fn get_profile(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    require_user(&session)?;
    let config = map_db(st.db.site_config())?;
    Ok(Json(ok(json!({
        "nickname": config.author.nickname,
        "contact": config.contact,
        "githubUrl": config.github_url,
        "aboutContent": config.about_content
    }))))
}

/// 保存个人资料（需登录 + CSRF/防重放）。
pub async fn save_profile(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ProfileBody>,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    require_user(&session)?;
    enforce_write(&st, &headers, &session, None)?;
    validate_profile(&body).map_err(|e| AppError::bad_request(&e))?;
    map_db(st.db.update_profile(
        body.nickname.trim(),
        body.contact.trim(),
        body.github_url.trim(),
        &body.about_content,
    ))?;
    Ok(Json(ok(json!({}))))
}

pub async fn me_posts(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<Qs>,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    let user = require_user(&session)?;
    let (posts, total, all, published, draft) = map_db(st.db.my_posts(
        &user.id,
        qs.get("status").map(String::as_str),
        qs.get("q").map(String::as_str),
        page_num(&qs),
        page_size(&qs),
    ))?;
    Ok(Json(ok(json!({
        "list": posts.iter().map(|p| post_json(p, false)).collect::<Vec<_>>(),
        "total": total, "page": page_num(&qs), "pageSize": page_size(&qs),
        "counts": { "all": all, "published": published, "draft": draft }
    }))))
}

pub async fn me_post(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    let user = require_user(&session)?;
    let post = map_db(st.db.my_post(&user.id, &id))?.ok_or_else(AppError::not_found)?;
    Ok(Json(ok(post_json(&post, true))))
}

pub async fn create_post(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PostInput>,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    enforce_write(&st, &headers, &session, None)?;
    let user = require_user(&session)?.clone();
    let input = clean_input(body);
    validate_input(&input).map_err(|e| AppError::bad_request(&e))?;
    let post = map_db(st.db.create_post(&user, &input))?;
    Ok(Json(ok(post_json(&post, true))))
}

#[derive(Deserialize)]
pub struct UpdateBody {
    #[serde(flatten)]
    input: PostInput,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    csrf_token: Option<String>,
}

pub async fn update_post(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<UpdateBody>,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    enforce_write(&st, &headers, &session, body.csrf_token.as_deref())?;
    let user = require_user(&session)?;
    let input = clean_input(body.input);
    validate_input(&input).map_err(|e| AppError::bad_request(&e))?;
    let post = map_db(st.db.update_post(&user.id, &id, &input, body.updated_at.as_deref()))?
        .ok_or_else(AppError::not_found)?;
    Ok(Json(ok(post_json(&post, true))))
}

#[derive(Deserialize)]
pub struct StatusBody {
    status: String,
    #[serde(default)]
    csrf_token: Option<String>,
}

pub async fn set_status(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<StatusBody>,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    enforce_write(&st, &headers, &session, body.csrf_token.as_deref())?;
    let user = require_user(&session)?;
    if body.status != "draft" && body.status != "published" {
        return Err(AppError::bad_request("状态不合法"));
    }
    if !map_db(st.db.set_status(&user.id, &id, &body.status))? {
        return Err(AppError::not_found());
    }
    let post = map_db(st.db.my_post(&user.id, &id))?.ok_or_else(AppError::not_found)?;
    Ok(Json(ok(post_json(&post, true))))
}

#[derive(Deserialize)]
pub struct DeleteBody {
    #[serde(default)]
    csrf_token: Option<String>,
}

pub async fn delete_post(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<DeleteBody>,
) -> AppResult<Json<Value>> {
    let session = require_session(&st, &headers)?;
    enforce_write(&st, &headers, &session, body.csrf_token.as_deref())?;
    let user = require_user(&session)?;
    if !map_db(st.db.soft_delete(&user.id, &id))? {
        return Err(AppError::not_found());
    }
    Ok(Json(ok(json!({}))))
}

#[derive(Deserialize)]
pub struct PreviewBody {
    content: String,
}

pub async fn markdown_preview(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<PreviewBody>,
) -> AppResult<Json<Value>> {
    // 匿名可用的渲染端点：限流防止被当作免费 CPU 渲染服务滥用
    if !st.security.rate_limit(&format!("md-preview:{}", client_ip(st.config.server.trust_proxy, &headers, peer.ip())), 30) {
        return Err(AppError::bad_request("请求过于频繁，请稍后再试"));
    }
    let rendered = st.markdown.render(&body.content);
    Ok(Json(ok(json!({ "html": rendered.html, "toc": rendered.toc }))))
}
