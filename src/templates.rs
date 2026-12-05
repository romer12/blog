use std::collections::HashMap;

use crate::markdown::{Rendered, TocItem};
use crate::models::{Author, Comment, FriendLink, Post, SiteConfig, Tag, User};
use crate::util::{avatar_color, esc, esc_attr, fmt_date, fmt_datetime, initial, relative_time, tag_slug};

pub struct PageCtx<'a> {
    pub title: &'a str,
    pub active: &'a str,
    pub detail: bool,
    pub user: Option<&'a User>,
    /// 当前页面所属文章的作者（详情页用于 header 与侧边栏作者卡片）。
    pub author: Option<&'a Author>,
    pub csrf: &'a str,
    pub canonical: &'a str,
    pub description: &'a str,
    pub noindex: bool,
    pub toc: &'a [TocItem],
    pub scripts: &'a [&'a str],
    pub main_class: &'a str,
    pub json_ld: Option<&'a str>,
    pub tag_slugs: &'a [(String, String)],
    pub assets: &'a HashMap<String, String>,
}

impl<'a> PageCtx<'a> {
    pub fn asset(&self, name: &str) -> String {
        self.assets
            .get(name)
            .cloned()
            .unwrap_or_else(|| format!("/static/assets/{}", name))
    }
}

const ICON_TAG: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M20.59 13.41 12 22l-9-9V3h10l7.59 7.59a2 2 0 0 1 0 2.82Z\"/><circle cx=\"7.5\" cy=\"7.5\" r=\"1\"/></svg>";
const ICON_SMILE: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"12\" cy=\"12\" r=\"10\"/><path d=\"M8 14s1.5 2 4 2 4-2 4-2\"/><path d=\"M9 9h.01M15 9h.01\"/></svg>";
const ICON_USER: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"12\" cy=\"8\" r=\"4\"/><path d=\"M4 21a8 8 0 0 1 16 0\"/></svg>";
const ICON_EDIT: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M12 20h9\"/><path d=\"M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z\"/></svg>";
const ICON_FILES: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z\"/><path d=\"M14 2v6h6M8 13h8M8 17h8\"/></svg>";
const ICON_LOGOUT: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4\"/><path d=\"m16 17 5-5-5-5M21 12H9\"/></svg>";
const ICON_LIST: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01\"/></svg>";
const ICON_SEARCH: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m20 20-4-4\"/></svg>";
const ICON_ARROW_RIGHT: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M5 12h14\"/><path d=\"m13 6 6 6-6 6\"/></svg>";
const ICON_ARROW_LEFT: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M19 12H5\"/><path d=\"m11 6-6 6 6 6\"/></svg>";
const ICON_GITHUB: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"currentColor\"><path d=\"M12 .297a12 12 0 0 0-3.793 23.385c.6.111.82-.26.82-.577v-2.04c-3.338.724-4.042-1.61-4.042-1.61-.546-1.387-1.333-1.757-1.333-1.757-1.09-.745.083-.73.083-.73 1.205.084 1.84 1.237 1.84 1.237 1.07 1.835 2.807 1.305 3.492.998.108-.775.418-1.305.76-1.605-2.665-.304-5.466-1.332-5.466-5.93 0-1.31.469-2.38 1.236-3.22-.124-.303-.536-1.523.117-3.176 0 0 1.008-.322 3.3 1.23a11.5 11.5 0 0 1 6.003 0c2.29-1.552 3.296-1.23 3.296-1.23.655 1.653.243 2.873.12 3.176.77.84 1.234 1.91 1.234 3.22 0 4.61-2.807 5.624-5.482 5.921.43.372.823 1.102.823 2.222v3.293c0 .32.216.694.825.576A12.001 12.001 0 0 0 12 .297Z\"/></svg>";
const ICON_MAIL: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"3\" y=\"5\" width=\"18\" height=\"14\" rx=\"2\"/><path d=\"m3.5 7 8.5 6 8.5-6\"/></svg>";
const ICON_EYE: &str = "<svg class=\"eye-on\" viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12Z\"/><circle cx=\"12\" cy=\"12\" r=\"3\"/></svg><svg class=\"eye-off\" viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M17.94 17.94A10.4 10.4 0 0 1 12 19c-6.5 0-10-7-10-7a18 18 0 0 1 5.06-5.94M9.9 4.24A9.1 9.1 0 0 1 12 4c6.5 0 10 8 10 8a18 18 0 0 1-2.16 3.19M1 1l22 22\"/><path d=\"M14.12 14.12a3 3 0 1 1-4.24-4.24\"/></svg>";

const ICON_LINK: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M10 13a5 5 0 0 0 7.07 0l3-3a5 5 0 0 0-7.07-7.07L11 4.9\"/><path d=\"M14 11a5 5 0 0 0-7.07 0l-3 3a5 5 0 0 0 7.07 7.07L13 19.1\"/></svg>";
const ICON_WEIBO: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"9.4\" cy=\"15.2\" r=\"4.6\" fill=\"currentColor\"/><path d=\"M16.4 5.4c2.4.5 3.9 2.4 3.9 4.7M15.7 8.8c1.2.2 1.9 1.1 1.9 2.2\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\"/></svg>";
const ICON_SHARE: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"18\" cy=\"5\" r=\"3\"/><circle cx=\"6\" cy=\"12\" r=\"3\"/><circle cx=\"18\" cy=\"19\" r=\"3\"/><path d=\"m8.6 13.5 6.8 4M15.4 6.5l-6.8 4\"/></svg>";
const ICON_X: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"currentColor\"><path d=\"M17.53 3H21l-7.19 8.21L22 21h-6.56l-4.28-5.6L6.2 21H2.73l7.51-8.58L2 3h6.56l4.03 5.33L17.53 3Zm-1.15 16h1.92L7.7 4.9H5.65L16.38 19Z\"/></svg>";

pub fn layout(ctx: &PageCtx<'_>, body: &str) -> String {
    let nav = [
        ("/", "首页"),
        ("/tags", "标签"),
        ("/archives", "归档"),
        ("/links", "友链"),
        ("/about", "关于"),
    ]
    .iter()
    .map(|(href, label)| {
        format!(
            "<a href=\"{}\" class=\"nav-link{}\">{}</a>",
            href,
            if ctx.active == *label { " active" } else { "" },
            label
        )
    })
    .collect::<Vec<_>>()
    .join("");

    let header_auth = match ctx.user {
        None => format!(
            "<a href=\"/login\" class=\"auth-btn\" id=\"authBtn\" title=\"登录 / 注册\">{}<span>登录</span></a>",
            ICON_USER
        ),
        Some(user) => {
            let name = esc(&user.nickname);
            let color = avatar_color(&user.nickname);
            let ch = initial(&user.nickname);
            format!(
                "<div class=\"user-menu\" id=\"userMenu\">\n  <button type=\"button\" class=\"user-avatar\" id=\"userAvatar\" style=\"background:{}\" aria-haspopup=\"true\" aria-label=\"用户菜单\" title=\"{}\">{}</button>\n  <div class=\"user-dropdown\" role=\"menu\">\n    <div class=\"user-dropdown-head\" id=\"userMenuName\">{}</div>\n    <a href=\"/write\" role=\"menuitem\">{}<span>写文章</span></a>\n    <a href=\"/manage\" role=\"menuitem\">{}<span>文章管理</span></a>\n    <a href=\"/profile\" role=\"menuitem\">{}<span>个人资料</span></a>\n    <button type=\"button\" role=\"menuitem\" data-logout-menu>{}<span>退出登录</span></button>\n  </div>\n</div>",
                color, name, ch, name, ICON_EDIT, ICON_FILES, ICON_USER, ICON_LOGOUT
            )
        }
    };

    let menu_btn = "<button class=\"menu-toggle\" aria-label=\"打开菜单\" aria-expanded=\"false\"><svg class=\"menu-icon-open\" viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\"><path d=\"M4 7h16M4 12h16M4 17h16\"/></svg><svg class=\"menu-icon-close\" viewBox=\"0 0 24 24\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\"><path d=\"M6 6l12 12M18 6 6 18\"/></svg></button>";

    let brand_extra = if ctx.detail {
        match ctx.author {
            Some(author) => {
                let name = esc(&author.nickname);
                let color = avatar_color(&author.nickname);
                let ch = initial(&author.nickname);
                format!(
                    "<a class=\"header-author\" href=\"/about\" aria-hidden=\"true\" tabindex=\"-1\"><span class=\"header-author-avatar\" style=\"background:{}\">{}</span><span class=\"header-author-name\">{}</span></a>",
                    color, ch, name
                )
            }
            None => String::new(),
        }
    } else {
        String::new()
    };
    let header_title = if ctx.detail {
        format!(
            "<div class=\"header-title\" id=\"headerTitle\" aria-hidden=\"true\"><span class=\"header-title-text\">{}</span></div>",
            esc(ctx.title)
        )
    } else {
        String::new()
    };

    let mobile_toc = if ctx.detail && !ctx.toc.is_empty() {
        format!(
            r#"
<button class="mobile-toc-btn" id="mobileTocBtn" aria-label="文章目录">
  <svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M8 6h13M8 12h13M8 18h13"/><circle cx="3.5" cy="6" r="1" fill="currentColor" stroke="none"/><circle cx="3.5" cy="12" r="1" fill="currentColor" stroke="none"/><circle cx="3.5" cy="18" r="1" fill="currentColor" stroke="none"/></svg>
</button>
<div class="mobile-toc-modal" id="mobileTocModal">
  <div class="mobile-toc-panel">
    <div class="mobile-toc-head"><h3>文章目录</h3><button class="mobile-toc-close" id="mobileTocClose" aria-label="关闭">✕</button></div>
    <div class="toc-content"><ul>{}</ul></div>
  </div>
</div>"#,
            toc_items(ctx.toc)
        )
    } else {
        String::new()
    };

    let main_class = if !ctx.main_class.is_empty() {
        ctx.main_class.to_string()
    } else if ctx.detail {
        "detail-layout".into()
    } else if ctx.title == "登录" || ctx.title == "注册" {
        "auth-layout".into()
    } else {
        String::new()
    };

    let noindex = if ctx.noindex {
        "<meta name=\"robots\" content=\"noindex,nofollow\">"
    } else {
        ""
    };
    let json_ld = ctx
        .json_ld
        .map(|v| format!("<script type=\"application/ld+json\">{}</script>", v))
        .unwrap_or_default();
    let scripts = ctx
        .scripts
        .iter()
        .map(|s| format!("<script src=\"{}\" defer></script>", ctx.asset(s)))
        .collect::<Vec<_>>()
        .join("");

    // 蒲公英背景只在首页铺：canonical 为 "/" 且不是文章详情页。
    // 画布是 <body> 的第一个子元素，靠 .dandelion-bg 的负 z-index 落到内容层之下。
    let dandelion = !ctx.detail && ctx.canonical == "/";
    let dandelion_canvas = if dandelion {
        "<canvas class=\"dandelion-bg\" id=\"dandelionBg\" aria-hidden=\"true\"></canvas>"
    } else {
        ""
    };
    let dandelion_js = if dandelion {
        format!(
            "<script src=\"{}\" defer></script>",
            ctx.asset("dandelion.js")
        )
    } else {
        String::new()
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>{title} · BlogMe</title>
<meta name="description" content="{description}">
<link rel="canonical" href="{canonical}">
<meta property="og:title" content="{title} · BlogMe">
<meta property="og:description" content="{description}">
<meta property="og:type" content="{og_type}">
<meta property="og:url" content="{canonical}">
<meta name="twitter:card" content="summary">
<meta name="csrf-token" content="{csrf}">
{noindex}
<link rel="stylesheet" href="{style}">
<link rel="stylesheet" href="{highlight_css}">
{json_ld}
</head>
<body>{dandelion_canvas}
<header class="site-header">
  <div class="wrap header-inner">
    <div class="brand-slot">
      <a class="logo" href="/"><span class="logo-mark">B</span> BlogMe</a>{brand_extra}
    </div>{header_title}
    <nav class="nav" id="siteNav">{nav}</nav>
    {menu_btn}
    <button class="theme-toggle" aria-label="切换主题">◐</button>
    {header_auth}
  </div>
</header>
<main class="wrap {main_class}">{body}</main>
<footer class="site-footer"><div class="wrap">BlogMe · 内容优先，结构清晰 · 服务端渲染</div></footer>
{mobile_toc}
<button class="back-to-top" id="backToTop" aria-label="回到顶部" title="回到顶部">
  <svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m18 15-6-6-6 6"/></svg>
</button>
<script src="{api_js}" defer></script>
<script src="{captcha_js}" defer></script>
<script src="{app_js}" defer></script>
{dandelion_js}
{scripts}
</body>
</html>"#,
        title = esc(ctx.title),
        description = esc_attr(ctx.description),
        canonical = esc_attr(ctx.canonical),
        og_type = if ctx.detail { "article" } else { "website" },
        csrf = esc_attr(ctx.csrf),
        noindex = noindex,
        style = ctx.asset("style.css"),
        highlight_css = ctx.asset("highlight.css"),
        json_ld = json_ld,
        brand_extra = brand_extra,
        header_title = header_title,
        nav = nav,
        menu_btn = menu_btn,
        header_auth = header_auth,
        main_class = main_class,
        body = body,
        mobile_toc = mobile_toc,
        api_js = ctx.asset("api.js"),
        captcha_js = ctx.asset("captcha.js"),
        app_js = ctx.asset("app.js"),
        dandelion_canvas = dandelion_canvas,
        dandelion_js = dandelion_js,
        scripts = scripts,
    )
}

fn toc_items(toc: &[TocItem]) -> String {
    // 目录结构契约（见 TOC-HIGHLIGHT.md）：
    // - li[data-level] 是层级唯一真源，2–6 为 Markdown 标题级别
    // - a[data-target] 指向正文标题 id
    // - .toc-indicator 是空容器，折线几何由 app.js 运行时生成
    let items: String = toc
        .iter()
        .map(|t| {
            format!(
                "<li class=\"toc-level-{level}\" data-level=\"{level}\"><a href=\"#{id}\" data-target=\"{id}\">{text}</a></li>",
                level = t.level,
                id = esc_attr(&t.id),
                text = esc(&t.text)
            )
        })
        .collect();
    format!(
        "<div class=\"toc-indicator\" aria-hidden=\"true\"><div class=\"toc-indicator-line\"></div><div class=\"toc-indicator-active\"></div></div><ul>{}</ul>",
        items
    )
}

pub fn toc_widget(toc: &[TocItem]) -> String {
    if toc.is_empty() {
        return String::new();
    }
    format!(
        "<nav class=\"widget toc-widget\"><h3>{}目录</h3><div class=\"toc-content\"><ul>{}</ul></div></nav>",
        ICON_LIST,
        toc_items(toc)
    )
}

fn tag_anchor(name: &str, ctx: &PageCtx<'_>) -> String {
    let slug = tag_slug(name, ctx.tag_slugs);
    format!(
        "<a class=\"post-tag\" href=\"/tags/{}\" title=\"查看标签 {}\">{}{}</a>",
        esc_attr(&slug),
        esc_attr(name),
        ICON_TAG,
        esc(name)
    )
}

pub fn post_card(p: &Post, ctx: &PageCtx<'_>) -> String {
    let tags: String = p.tags.iter().map(|t| tag_anchor(t, ctx)).collect();
    format!(
        r#"<article class="post-card box-shadow">
    <div class="post-card-link">
      <div class="post-card-body">
        <h2><a href="/posts/{slug}">{title}</a></h2>
        <div class="post-meta">
          <span>{author}</span><span class="dot">·</span><span>{date}</span><span class="dot">·</span><span>{views} 阅读</span>
        </div>
        <p class="post-summary" title="{summary_attr}">{summary}</p>
        {tags}
      </div>
      <a class="post-thumb" href="/posts/{slug}" aria-label="{title_attr}" style="background:var(--brand-grad)"><span>{initial}</span></a>
    </div>
  </article>"#,
        slug = esc_attr(&p.slug),
        title = esc(&p.title),
        title_attr = esc_attr(&p.title),
        author = esc(&p.author.nickname),
        date = fmt_date(p.published_at.as_deref()),
        views = p.views,
        summary_attr = esc_attr(&p.summary),
        summary = esc(&p.summary),
        tags = if tags.is_empty() { String::new() } else { format!("<div class=\"post-tags\">{}</div>", tags) },
        initial = initial(&p.title),
    )
}

fn plain_bio(markdown: &str) -> String {
    for line in markdown.lines() {
        let text = line.trim();
        if text.is_empty()
            || text.starts_with('#')
            || text.starts_with("- ")
            || text.starts_with("* ")
            || text.starts_with("> ")
            || text.chars().next().is_some_and(|c| c.is_ascii_digit())
        {
            continue;
        }
        let clean = text
            .replace("**", "")
            .replace('`', "")
            .replace("~~", "");
        return clean;
    }
    "探索技术边界，记录成长点滴。".into()
}

/// 联系方式看起来像邮箱时渲染成 mailto 链接，否则作为纯文本展示。
fn is_email_like(s: &str) -> bool {
    !s.is_empty()
        && s.contains('@')
        && !s.contains("://")
        && !s.chars().any(|c| c.is_whitespace())
}

fn author_card_inner(author: &Author, config: &SiteConfig) -> String {
    let color = avatar_color(&author.nickname);
    let ch = initial(&author.nickname);
    let mut contacts = String::new();
    let gh = config.github_url.trim();
    if !gh.is_empty() {
        contacts.push_str(&format!(
            "<a class=\"contact-icon\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\" title=\"GitHub\" aria-label=\"GitHub\">{}</a>",
            esc_attr(gh), ICON_GITHUB
        ));
    }
    let contact = config.contact.trim();
    if !contact.is_empty() {
        if is_email_like(contact) {
            contacts.push_str(&format!(
                "<a class=\"contact-icon\" href=\"mailto:{}\" title=\"{}\" aria-label=\"联系方式\">{}</a>",
                esc_attr(contact), esc_attr(contact), ICON_MAIL
            ));
        } else {
            contacts.push_str(&format!(
                "<span class=\"contact-icon contact-text\" title=\"联系方式：{}\" aria-label=\"联系方式：{}\">{}</span>",
                esc_attr(contact), esc_attr(contact), ICON_MAIL
            ));
        }
    }
    let contacts_html = if contacts.is_empty() {
        String::new()
    } else {
        format!("<div class=\"author-contacts\">{}</div>", contacts)
    };
    format!(
        r#"<div class="widget author-card box-shadow">
    <div class="author-avatar" style="background:{color}"><span>{ch}</span></div>
    <h3>{name}</h3>
    <p class="author-bio">{bio}</p>
    {contacts}
  </div>"#,
        color = color,
        ch = ch,
        name = esc(&author.nickname),
        bio = esc(plain_bio(&config.about_content)),
        contacts = contacts_html,
    )
}

/// 站点作者卡片（标签、归档等非详情页使用）。
pub fn author_card(config: &SiteConfig) -> String {
    author_card_inner(&config.author, config)
}

pub fn tag_cloud(tags: &[Tag]) -> String {
    if tags.is_empty() {
        return String::new();
    }
    let items = tags
        .iter()
        .map(|t| {
            let size = 0.78 + t.count.min(5) as f64 * 0.09;
            format!(
                "<a class=\"tag-cloud-item\" href=\"/tags/{}\" style=\"font-size:{:.2}rem\" title=\"{} 篇文章\">{}</a>",
                esc_attr(&t.slug),
                size,
                t.count,
                esc(&t.name)
            )
        })
        .collect::<String>();
    format!("<div class=\"widget tag-cloud-widget box-shadow\"><h3>标签云</h3><div class=\"tag-cloud\">{}</div></div>", items)
}

pub fn recommend_widget(posts: &[Post]) -> String {
    if posts.is_empty() {
        return String::new();
    }
    let items = posts
        .iter()
        .map(|p| {
            format!(
                "<a class=\"recommend-item\" href=\"/posts/{}\" title=\"{}\"><span class=\"recommend-title\">{}</span></a>",
                esc_attr(&p.slug),
                esc_attr(&p.title),
                esc(&p.title)
            )
        })
        .collect::<String>();
    format!("<div class=\"widget recommend-widget box-shadow\"><h3>推荐文章</h3><div class=\"recommend-list\">{}</div></div>", items)
}

pub fn search_widget() -> String {
    format!(
        r#"<div class="widget search-widget box-shadow">
    <h3>搜索</h3>
    <div class="search-form">
      <input type="search" id="siteSearchInput" placeholder="搜索标题、摘要或标签..." autocomplete="off" aria-label="搜索文章">
      <button type="button" id="siteSearchBtn" aria-label="搜索">{icon}</button>
    </div>
    <p class="search-tip" id="searchTip" hidden></p>
  </div>"#,
        icon = ICON_SEARCH
    )
}

pub fn sidebar(
    ctx: &PageCtx<'_>,
    config: &SiteConfig,
    tags: &[Tag],
    recommend: &[Post],
    detail: bool,
    show_search: bool,
    show_author: bool,
) -> String {
    let secondary = if detail {
        toc_widget(ctx.toc)
    } else {
        format!("{}{}", tag_cloud(tags), recommend_widget(recommend))
    };
    // 详情页侧栏只保留目录，不再展示个人信息卡片
    let author_widget = if detail {
        String::new()
    } else if show_author {
        author_card(config)
    } else {
        String::new()
    };
    format!(
        "<aside class=\"sidebar\">{}{}{}</aside>",
        author_widget,
        if show_search { search_widget() } else { String::new() },
        secondary
    )
}

const EMOJI_GROUPS: &[(&str, &[&str])] = &[
    (
        "笑脸表情",
        &["😀","😃","😄","😁","😆","😅","🤣","😂","🙂","🙃","😉","😊","😇","🥰","😍","🤩","😘","😋","😛","🤪","🤨","🧐","🤓","😎","🥳","😏","😒","😔","😢","😭","😤","😡","🤯","😱","🥺","😴","🤔","🤗","🤭","😬","🙄"],
    ),
    (
        "手势与人",
        &["👍","👎","👏","🙌","🤝","👌","✌️","🤞","🤟","🤙","👊","✋","🙏","💪","👀","🫶","👋","🤌"],
    ),
    (
        "情感与符号",
        &["❤️","🧡","💛","💚","💙","💜","💔","💯","✨","🌟","⭐","🔥","⚡","💥","✅","❌","❓","❗","💬","💡","🎉","🎊","🏆","🎯"],
    ),
    (
        "物品与自然",
        &["☕","🍺","🍻","🍕","🍔","🎂","🐛","🐞","🌈","🌸","🍀","🌙","☀️","🚀","💻","📝","📚","🔧","🎁","🔍","🐱","🐶","🧩","🛠️"],
    ),
];

fn comment_avatar(name: &str) -> String {
    format!(
        "<div class=\"comment-avatar\" style=\"background:{}\">{}</div>",
        avatar_color(name),
        initial(name)
    )
}

pub fn comment_form(user: Option<&User>) -> String {
    let guest_fields = if user.is_some() { " hidden" } else { "" };
    let user_bar = if user.is_some() { "" } else { " hidden" };
    let user_name = user.map(|u| u.nickname.as_str()).unwrap_or("");
    let groups = EMOJI_GROUPS
        .iter()
        .map(|(title, items)| {
            let buttons = items
                .iter()
                .map(|e| {
                    format!(
                        "<button type=\"button\" class=\"emoji-item\" data-emoji=\"{}\" aria-label=\"插入 {}\">{}</button>",
                        esc_attr(e), esc_attr(e), e
                    )
                })
                .collect::<String>();
            format!(
                "<div class=\"emoji-group\"><p class=\"emoji-group-title\">{}</p><div class=\"emoji-grid\">{}</div></div>",
                title, buttons
            )
        })
        .collect::<String>();
    format!(
        r#"<div class="comment-form" data-comment-form>
    <div class="comment-form-avatar">{guest_avatar}</div>
    <div class="comment-form-main">
      <div class="comment-guest-fields" data-guest-fields{guest_hidden}>
        <div class="field-row">
          <input type="text" class="cf-input" data-cf-name placeholder="昵称 *" autocomplete="nickname" aria-label="昵称">
          <input type="email" class="cf-input" data-cf-email placeholder="邮箱 *" autocomplete="email" aria-label="邮箱">
          <input type="text" class="cf-input" data-cf-site placeholder="网址（选填）" autocomplete="url" aria-label="网址">
        </div>
      </div>
      <div class="comment-user-bar" data-user-bar{user_hidden}>
        {icon_user} <span>以 <strong data-cf-username>{user_name}</strong> 身份发表</span>
        <button type="button" class="logout-link" data-logout>退出登录</button>
      </div>
      <div class="replying-bar" data-replying-bar hidden>
        <span>正在回复 <strong data-replying-name></strong></span>
        <button type="button" class="reply-cancel" data-reply-cancel>取消回复</button>
      </div>
      <div class="comment-editor">
        <textarea class="cf-textarea" data-cf-content placeholder="写下你的评论，支持 emoji..." rows="3"></textarea>
        <button type="button" class="emoji-toggle" data-emoji-toggle aria-label="插入 emoji">{icon_smile}</button>
        <div class="emoji-panel" data-emoji-panel hidden>{groups}</div>
      </div>
      <div class="comment-form-foot">
        <span class="comment-form-tip" data-cf-tip></span>
        <button type="button" class="btn-primary" data-cf-submit>发表评论</button>
      </div>
    </div>
  </div>"#,
        guest_avatar = comment_avatar("访客"),
        guest_hidden = guest_fields,
        user_hidden = user_bar,
        user_name = esc(user_name),
        icon_user = ICON_USER,
        icon_smile = ICON_SMILE,
        groups = groups,
    )
}

fn render_comment(c: &Comment) -> String {
    let replies = c
        .replies
        .iter()
        .map(render_comment)
        .collect::<String>();
    format!(
        r#"<div class="comment-item">
    {avatar}
    <div class="comment-main">
      <div class="comment-head"><span class="comment-author">{name}</span><span class="comment-time">{time}</span></div>
      <div class="comment-text">{content}</div>
      <div class="comment-actions">
        <button class="like-btn" data-id="{id}" data-likes="{likes}"><span class="heart">♡</span> <span class="like-count">{likes}</span></button>
        <button class="reply-btn" data-reply-id="{id}" data-reply-name="{reply_name}">回复</button>
      </div>
      {replies_html}
    </div>
  </div>"#,
        avatar = comment_avatar(&c.author_name),
        name = esc(&c.author_name),
        time = relative_time(&c.created_at),
        content = esc(&c.content),
        id = esc_attr(&c.id),
        reply_name = esc_attr(&c.author_name),
        likes = c.likes,
        replies_html = if replies.is_empty() { String::new() } else { format!("<div class=\"replies\">{}</div>", replies) },
    )
}

pub fn count_comments(list: &[Comment]) -> usize {
    list.iter().map(|c| 1 + count_comments(&c.replies)).sum()
}

pub fn render_comments(list: &[Comment], slug: &str, user: Option<&User>) -> String {
    format!(
        r#"<section class="comments-section" data-comments-section data-slug="{slug}">
    <h2 class="section-title">评论 <span class="count-badge">共 {count} 条</span></h2>
    {form}
    <div class="comment-list">{items}</div>
  </section>"#,
        slug = esc_attr(slug),
        count = count_comments(list),
        form = comment_form(user),
        items = list.iter().map(render_comment).collect::<String>(),
    )
}

pub fn home_body(posts: &[Post], total: i64, q: &str, ctx: &PageCtx<'_>) -> String {
    let cards = posts.iter().map(|p| post_card(p, ctx)).collect::<String>();
    let head = if q.is_empty() {
        format!("<h2>最新文章</h2><span>共 {} 篇</span>", total)
    } else {
        format!("<h2>搜索结果</h2><span>找到 {} 篇</span>", total)
    };
    let has_more = (posts.len() as i64) < total;
    let next_cursor = posts
        .last()
        .map(|p| format!("{}|{}", p.published_at.as_deref().unwrap_or(""), p.id))
        .unwrap_or_default();
    let loader = if cards.is_empty() {
        String::new()
    } else if has_more {
        "<div class=\"post-loader\" data-post-loader><span class=\"post-loader-spinner\"></span>加载中…</div>".into()
    } else {
        "<p class=\"list-end\" data-list-end>— 到底啦 —</p>".into()
    };
    format!(
        "<div class=\"content-col\"><div class=\"section-head\">{head}</div><div class=\"post-list\" data-post-list data-cursor=\"{cursor}\" data-has-more=\"{has_more}\" data-q=\"{q_attr}\">{list_html}</div>{loader}</div>",
        head = head,
        cursor = esc_attr(&next_cursor),
        has_more = if has_more { "true" } else { "false" },
        q_attr = esc_attr(q),
        list_html = if cards.is_empty() { "<p class=\"manage-empty\">没有找到匹配的文章。</p>".into() } else { cards },
        loader = loader,
    )
}

pub fn pager(path: &str, page: i64, total_pages: i64, extra: &str) -> String {
    if total_pages <= 1 {
        return String::new();
    }
    let mut out = String::from("<nav class=\"pager\">");
    if page > 1 {
        out.push_str(&format!(
            "<a class=\"page-link\" href=\"{}?page={}{}\">上一页</a>",
            path, page - 1, extra
        ));
    }
    out.push_str(&format!("<span>第 {} / {} 页</span>", page, total_pages));
    if page < total_pages {
        out.push_str(&format!(
            "<a class=\"page-link\" href=\"{}?page={}{}\">下一页</a>",
            path, page + 1, extra
        ));
    }
    out.push_str("</nav>");
    out
}

/// 文章底部分享条。微博 / X 的链接先留空，由 app.js 运行时按 location.href 拼，
/// 这样换域名、换端口都不用重建页面；只有复制链接和系统分享是纯前端能力。
fn share_bar(title: &str) -> String {
    // 用 r##"…"##：内联的 href="#" 里含 "#"，会被 r#"…"# 当成结束符
    format!(
        r##"<div class="share-bar" data-share-bar data-share-title="{title}">
        <span class="share-bar-label">分享这篇文章</span>
        <button type="button" class="share-btn" data-share-copy>{link}<span>复制链接</span></button>
        <a class="share-btn" data-share-weibo href="#" target="_blank" rel="noopener">{weibo}<span>微博</span></a>
        <a class="share-btn" data-share-x href="#" target="_blank" rel="noopener">{x}<span>X</span></a>
        <button type="button" class="share-btn" data-share-native hidden>{share}<span>系统分享</span></button>
      </div>"##,
        title = esc_attr(title),
        link = ICON_LINK,
        weibo = ICON_WEIBO,
        x = ICON_X,
        share = ICON_SHARE,
    )
}

pub fn detail_body(post: &Post, rendered: &Rendered, prev: Option<&Post>, next: Option<&Post>, comments: &[Comment], ctx: &PageCtx<'_>) -> String {
    let tags = post.tags.iter().map(|t| tag_anchor(t, ctx)).collect::<String>();
    let post_nav = if prev.is_some() || next.is_some() {
        format!(
            "<nav class=\"post-nav\">\n    {}\n    {}\n  </nav>",
            prev.map(|p| format!(
                "<a class=\"post-nav-item prev\" href=\"/posts/{}\"><span class=\"post-nav-label\">{}<span>上一篇</span></span><span class=\"post-nav-title\">{}</span></a>",
                esc_attr(&p.slug), ICON_ARROW_LEFT, esc(&p.title)
            )).unwrap_or_else(|| "<span class=\"post-nav-item placeholder\"></span>".into()),
            next.map(|p| format!(
                "<a class=\"post-nav-item next\" href=\"/posts/{}\"><span class=\"post-nav-label\"><span>下一篇</span>{}</span><span class=\"post-nav-title\">{}</span></a>",
                esc_attr(&p.slug), ICON_ARROW_RIGHT, esc(&p.title)
            )).unwrap_or_else(|| "<span class=\"post-nav-item placeholder\"></span>".into()),
        )
    } else {
        String::new()
    };
    format!(
        r#"<div class="content-col detail-content">
    <article class="post-detail">
      <a href="/" class="back-link">{icon_back}<span>返回列表</span></a>
      <h1 class="post-title">{title}</h1>
      <div class="post-info"><span>{author}</span><span class="dot">·</span><span>{date}</span><span class="dot">·</span><span>{views} 阅读</span></div>
      {lead}
      <div class="post-content">{html}</div>
      {tags}
      {share}
    </article>
    {nav}
    <section class="comments-panel">{comments}</section>
  </div>"#,
        title = esc(&post.title),
        author = esc(&post.author.nickname),
        date = fmt_date(post.published_at.as_deref()),
        views = post.views,
        lead = if post.summary.is_empty() { String::new() } else { format!("<p class=\"post-lead\">{}</p>", esc(&post.summary)) },
        html = rendered.html,
        tags = if tags.is_empty() { String::new() } else { format!("<div class=\"detail-tags\">{}</div>", tags) },
        share = share_bar(&post.title),
        nav = post_nav,
        comments = render_comments(comments, &post.slug, ctx.user),
        icon_back = ICON_ARROW_LEFT,
    )
}

pub fn tags_body(groups: &[(Tag, Vec<Post>)], _ctx: &PageCtx<'_>) -> String {
    let cards = groups
        .iter()
        .map(|(tag, posts)| {
            let items = posts
                .iter()
                .map(|p| format!(
                    "<a class=\"cat-post\" href=\"/posts/{}\">{} <time>{}</time></a>",
                    esc_attr(&p.slug), esc(&p.title), fmt_date(p.published_at.as_deref())
                ))
                .collect::<String>();
            format!(
                "<section class=\"cat-group\"><div class=\"cat-group-head\"><h2>{icon}{name} <span>{count}</span></h2><a class=\"cat-more\" href=\"/tags/{slug}\" title=\"查看 {name_attr} 标签的全部文章\">更多{arrow}</a></div>{items}</section>",
                icon = ICON_TAG,
                name = esc(&tag.name),
                name_attr = esc_attr(&tag.name),
                count = posts.len(),
                slug = esc_attr(&tag.slug),
                arrow = ICON_ARROW_RIGHT,
                items = items,
            )
        })
        .collect::<String>();
    format!(
        "<div class=\"content-col\"><div class=\"page-head\"><h1>标签</h1><p>按标签浏览文章</p></div><div class=\"cat-grid\">{}</div></div>",
        cards
    )
}

pub fn tag_body(tag: &Tag, posts: &[Post], ctx: &PageCtx<'_>) -> String {
    let cards = posts.iter().map(|p| post_card(p, ctx)).collect::<String>();
    format!(
        r#"<div class="content-col">
    <div class="page-head">
      <a href="/tags" class="back-link">{icon_back}<span>返回全部标签</span></a>
      <h1>{icon} {name}</h1>
      <p>共 {count} 篇文章</p>
    </div>
    <div class="post-list">{cards}</div>
  </div>"#,
        icon = ICON_TAG,
        icon_back = ICON_ARROW_LEFT,
        name = esc(&tag.name),
        count = posts.len(),
        cards = cards,
    )
}

pub fn archives_body(groups: &[(i32, Vec<Post>)]) -> String {
    let years = groups
        .iter()
        .map(|(year, posts)| {
            let entries = posts
                .iter()
                .map(|p| {
                    format!(
                        "<a class=\"timeline-entry\" href=\"/posts/{}\"><span class=\"timeline-node\"></span><time>{}</time><span class=\"timeline-title\">{}</span></a>",
                        esc_attr(&p.slug), fmt_date(p.published_at.as_deref()), esc(&p.title)
                    )
                })
                .collect::<String>();
            format!(
                "<section class=\"timeline-year\"><h2>{} <span>{} 篇</span></h2><div class=\"timeline-list\">{}</div></section>",
                year, posts.len(), entries
            )
        })
        .collect::<String>();
    format!(
        "<div class=\"content-col\"><div class=\"page-head\"><h1>归档</h1><p>按时间回顾所有文章</p></div><div class=\"timeline\">{}</div></div>",
        years
    )
}

pub fn links_body(links: &[FriendLink]) -> String {
    let cards = links
        .iter()
        .map(|l| {
            // 友链图标同样使用主题绿渐变，与全站色调统一
            format!(
                "<a class=\"link-card\" href=\"{}\" target=\"_blank\" rel=\"noopener\"><div class=\"link-logo\" style=\"background:var(--brand-grad)\">{}</div><h3>{}</h3><p>{}</p></a>",
                esc_attr(&l.url), initial(&l.name), esc(&l.name), esc(&l.description)
            )
        })
        .collect::<String>();
    format!(
        "<div class=\"content-col\"><div class=\"page-head\"><h1>友链</h1><p>一些值得一看的站点</p></div><div class=\"link-grid\">{}</div></div>",
        cards
    )
}

pub fn about_body(
    config: &SiteConfig,
    rendered: &Rendered,
    messages: &[Comment],
    user: Option<&User>,
) -> String {
    let list = messages
        .iter()
        .map(|m| {
            format!(
                "<div class=\"comment-item\">{avatar}<div class=\"comment-main\"><div class=\"comment-head\"><span class=\"comment-author\">{name}</span><span class=\"comment-time\">{time}</span></div><div class=\"comment-text\">{content}</div></div></div>",
                avatar = comment_avatar(&m.author_name),
                name = esc(&m.author_name),
                time = relative_time(&m.created_at),
                content = esc(&m.content),
            )
        })
        .collect::<String>();
    let name = esc(&config.author.nickname);
    let color = avatar_color(&config.author.nickname);
    let ch = initial(&config.author.nickname);
    let mut links = String::new();
    let gh = config.github_url.trim();
    if !gh.is_empty() {
        links.push_str(&format!(
            "<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">GitHub ↗</a>",
            esc_attr(gh)
        ));
    }
    let contact = config.contact.trim();
    if !contact.is_empty() {
        if is_email_like(contact) {
            links.push_str(&format!(
                "<a href=\"mailto:{}\">{}</a>",
                esc_attr(contact),
                esc(contact)
            ));
        } else {
            links.push_str(&format!("<span>{}</span>", esc(contact)));
        }
    }
    let profile = format!(
        r#"<section class="about-profile">
    <div class="about-profile-avatar" style="background:{color}">{ch}</div>
    <div class="about-profile-info">
      <h1>{name}</h1>
      <div class="about-profile-links">{links}</div>
    </div>
  </section>"#,
        color = color,
        ch = ch,
        name = name,
        links = links,
    );
    let guest_hidden = if user.is_some() { " hidden" } else { "" };
    let user_hidden = if user.is_some() { "" } else { " hidden" };
    let user_name = user.map(|u| u.nickname.as_str()).unwrap_or("");
    let message_form = format!(
        r#"<div class="comment-form" data-message-form>
    <div class="comment-form-avatar">{guest_avatar}</div>
    <div class="comment-form-main">
      <div class="comment-guest-fields" data-message-guest{guest_hidden}>
        <div class="field-row">
          <input type="text" class="cf-input" data-message-name placeholder="昵称 *" autocomplete="nickname" aria-label="昵称">
          <input type="email" class="cf-input" data-message-email placeholder="邮箱 *" autocomplete="email" aria-label="邮箱">
        </div>
      </div>
      <div class="comment-user-bar" data-message-user{user_hidden}>
        {icon_user} <span>以 <strong>{user_name}</strong> 身份留言</span>
        <button type="button" class="logout-link" data-logout>退出登录</button>
      </div>
      <div class="comment-editor">
        <textarea class="cf-textarea" data-message-content placeholder="写下你的留言，展示在留言墙..." rows="3"></textarea>
      </div>
      <div class="comment-form-foot">
        <span class="comment-form-tip" data-message-tip></span>
        <button type="button" class="btn-primary" data-message-submit>发表留言</button>
      </div>
    </div>
  </div>"#,
        guest_avatar = comment_avatar("访客"),
        guest_hidden = guest_hidden,
        user_hidden = user_hidden,
        user_name = esc(user_name),
        icon_user = ICON_USER,
    );
    format!(
        r#"<div class="content-col">
  {profile}
  <div class="post-content about-content">{about}</div>
  <section class="comments-section">
    <h2 class="section-title">留言墙</h2>
    {message_form}
    <div class="comment-list">{list}</div>
  </section>
</div>"#,
        profile = profile,
        about = rendered.html,
        message_form = message_form,
        list = list,
    )
}

/// 个人资料编辑页（仅登录用户可见）。表单值由服务端直接注入，无需额外 GET 请求。
pub fn profile_body(config: &SiteConfig) -> String {
    format!(
        r#"<div class="profile-page">
  <div class="profile-card">
    <div class="profile-head">
      <h1>个人资料</h1>
      <p>这里填写的信息会展示在「关于」页面，以及各页面侧边栏的作者卡片中。</p>
    </div>
    <form class="profile-form" data-profile-form>
      <label class="profile-field">
        <span>显示昵称</span>
        <input type="text" name="nickname" data-profile-nickname value="{nickname}" maxlength="40" autocomplete="nickname" required>
      </label>
      <label class="profile-field">
        <span>联系方式</span>
        <input type="text" name="contact" data-profile-contact value="{contact}" maxlength="100" placeholder="邮箱、微信、QQ 或其他联系方式">
        <small>填写邮箱时会自动显示为可点击的邮件链接。</small>
      </label>
      <label class="profile-field">
        <span>GitHub 地址</span>
        <input type="text" name="githubUrl" data-profile-github value="{github}" maxlength="200" placeholder="https://github.com/yourname">
        <small>留空则不显示 GitHub 图标；需以 http:// 或 https:// 开头。</small>
      </label>
      <label class="profile-field">
        <span>个人介绍</span>
        <textarea name="aboutContent" data-profile-about rows="12" placeholder="支持 Markdown，内容将展示在「关于」页面">{about}</textarea>
        <small>支持 Markdown 语法；保存后「关于」页面立即生效。</small>
      </label>
      <div class="profile-actions">
        <button type="button" class="btn-secondary" data-profile-preview>预览介绍</button>
        <a class="profile-link" href="/about" target="_blank" rel="noopener">查看关于页 ↗</a>
        <button type="submit" class="btn-primary" data-profile-submit>保存资料</button>
      </div>
      <p class="profile-status" data-profile-status hidden></p>
      <div class="profile-preview post-content" data-profile-preview-box hidden></div>
    </form>
  </div>
</div>"#,
        nickname = esc_attr(&config.author.nickname),
        contact = esc_attr(&config.contact),
        github = esc_attr(&config.github_url),
        about = esc(&config.about_content),
    )
}

pub fn auth_body(
    mode: &str,
    csrf: &str,
    redirect: &str,
    captcha_enabled: bool,
    allow_registration: bool,
) -> String {
    let is_login = mode == "login";
    let title = if is_login { "登录" } else { "注册" };
    let fields = if is_login {
        format!(
            "<label class=\"auth-field\"><span>用户名或邮箱</span><input type=\"text\" name=\"account\" data-auth-account placeholder=\"请输入用户名或邮箱\" autocomplete=\"username\" required></label><label class=\"auth-field\"><span>密码</span>{}</label>",
            pwd_input("data-auth-password", "password", "请输入密码", "current-password")
        )
    } else {
        format!(
            "<label class=\"auth-field\"><span>昵称</span><input type=\"text\" name=\"nickname\" data-auth-name placeholder=\"怎么称呼你\" autocomplete=\"nickname\" required></label><label class=\"auth-field\"><span>邮箱</span><input type=\"email\" name=\"email\" data-auth-email placeholder=\"you@example.com\" autocomplete=\"email\" required></label><label class=\"auth-field\"><span>密码</span>{}</label><label class=\"auth-field\"><span>确认密码</span>{}</label>",
            pwd_input("data-auth-password", "password", "至少 6 位", "new-password"),
            pwd_input("data-auth-password2", "password2", "再次输入密码", "new-password")
        )
    };
    let switch = if is_login {
        if allow_registration {
            "还没有账号？<a href=\"/register\">立即注册</a>"
        } else {
            "注册已关闭，请联系站点管理员"
        }
    } else {
        "已有账号？<a href=\"/login\">立即登录</a>"
    };
    let captcha_block = if captcha_enabled {
        r#"
        <div class="auth-captcha">
          <div class="captcha-mount" data-captcha-mount>
            <button type="button" class="captcha-loading" data-captcha-refresh disabled>验证码加载中…</button>
          </div>
          <input type="hidden" name="captcha_solution" data-captcha-solution value="">
        </div>"#
    } else {
        ""
    };
    let captcha_attr = if captcha_enabled { " data-captcha-enabled=\"true\"" } else { "" };
    format!(
        r#"<div class="auth-page">
    <div class="auth-card">
      <a href="/" class="auth-brand"><span class="logo-mark">B</span> BlogMe</a>
      <h1>{title}</h1>
      <p class="auth-subtitle">{subtitle}</p>
      <form class="auth-form" data-auth-form data-mode="{mode}"{captcha_attr} method="post" action="/{mode}">
        <input type="hidden" name="redirect" value="{redirect}">
        <input type="hidden" name="csrf_token" value="{csrf}">
        {fields}
        {captcha_block}
        <p class="auth-error" data-auth-error hidden></p>
        <button type="submit" class="btn-primary auth-submit">{title}</button>
      </form>
      <p class="auth-switch">{switch}</p>
    </div>
  </div>"#,
        title = title,
        subtitle = if is_login { "欢迎回来，登录后即可写文章与评论" } else { "创建账号，开始记录与互动" },
        mode = mode,
        captcha_attr = captcha_attr,
        captcha_block = captcha_block,
        csrf = esc_attr(csrf),
        redirect = esc_attr(redirect),
        fields = fields,
        switch = switch,
    )
}

fn pwd_input(attr: &str, name: &str, ph: &str, ac: &str) -> String {
    format!(
        "<span class=\"pwd-wrap\"><input type=\"password\" {} name=\"{}\" placeholder=\"{}\" autocomplete=\"{}\"><button type=\"button\" class=\"pwd-toggle\" data-pwd-toggle aria-label=\"显示密码\" title=\"显示/隐藏密码\">{}</button></span>",
        attr, name, ph, ac, ICON_EYE
    )
}

fn tool_button(cmd: &str, title: &str, label: &str) -> String {
    format!(
        "<button type=\"button\" class=\"md-tool\" data-md=\"{}\" title=\"{}\" aria-label=\"{}\">{}</button>",
        cmd, title, title, label
    )
}

pub fn write_body(post: Option<&Post>, all_tags: &[Tag]) -> String {
    let editing = post.is_some();
    let p = post.cloned().unwrap_or_else(|| Post {
        id: String::new(), slug: String::new(), title: String::new(), summary: String::new(),
        content: String::new(), author: Author { id: String::new(), nickname: String::new(), avatar: String::new() },
        tags: Vec::new(), status: "draft".into(), views: 0, published_at: None,
        created_at: String::new(), updated_at: String::new(), colors: Vec::new(),
    });
    let id_attr = if editing {
        format!(" data-post-id=\"{}\"", esc_attr(&p.id))
    } else {
        String::new()
    };
    let updated_attr = if editing {
        format!(" data-updated-at=\"{}\"", esc_attr(&p.updated_at))
    } else {
        String::new()
    };
    let all_tags_attr = esc_attr(&serde_json::to_string(
        &all_tags.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
    ).unwrap_or_else(|_| "[]".into()));
    format!(
        r#"<div class="editor-page" data-page="write"{id_attr}{updated_attr} data-all-tags="{all_tags_attr}">
  <div class="editor-head">
    <h1 data-editor-heading>{heading}</h1>
    <div class="editor-actions">
      <span class="editor-status" data-editor-status></span>
      <button type="button" class="btn-ghost" data-save-draft>保存草稿</button>
      <button type="button" class="btn-primary" data-publish>发布</button>
    </div>
  </div>
  <input type="text" class="editor-title" data-f-title placeholder="文章标题" maxlength="120" aria-label="文章标题" value="{title}">
  <div class="editor-meta">
    <div class="editor-input tag-picker" data-tag-picker>
      <div class="tag-chips" data-tag-chips></div>
      <div class="tag-bank" data-tag-bank aria-label="现有标签，点击选择或取消"></div>
      <input type="text" class="tag-input" data-tag-input placeholder="输入新标签，按 Enter 添加" aria-label="新增标签" autocomplete="off" maxlength="30">
      <input type="hidden" data-f-tags value="{tags}">
    </div>
    <input type="text" class="editor-input" data-f-summary placeholder="摘要（选填，留空则自动截取正文）" maxlength="200" aria-label="摘要" value="{summary}">
  </div>
  <div class="md-toolbar">
    {tools1}<span class="md-sep"></span>{tools2}<span class="md-sep"></span>{tools3}
    <span class="md-spacer"></span>
    <div class="md-views" role="group" aria-label="视图">
      <button type="button" class="md-view" data-view="edit">编辑</button>
      <button type="button" class="md-view active" data-view="split">分栏</button>
      <button type="button" class="md-view" data-view="preview">预览</button>
    </div>
  </div>
  <div class="md-panes" data-panes="split">
    <textarea class="md-input" data-f-content placeholder="用 Markdown 写点什么吧……" spellcheck="false" aria-label="正文">{content}</textarea>
    <div class="md-preview post-content" data-preview></div>
  </div>
</div>"#,
        id_attr = id_attr,
        updated_attr = updated_attr,
        all_tags_attr = all_tags_attr,
        heading = if editing { "编辑文章" } else { "写文章" },
        title = esc_attr(&p.title),
        tags = esc_attr(&p.tags.join(", ")),
        summary = esc_attr(&p.summary),
        content = esc(&p.content),
        tools1 = format!(
            "{}{}{}{}",
            tool_button("h2", "标题", "H"),
            tool_button("bold", "加粗 (Ctrl+B)", "<b>B</b>"),
            tool_button("italic", "斜体 (Ctrl+I)", "<i>I</i>"),
            tool_button("strike", "删除线", "<s>S</s>")
        ),
        tools2 = format!(
            "{}{}{}{}{}{}",
            tool_button("quote", "引用", "❝"),
            tool_button("ul", "无序列表", "•&#8239;≡"),
            tool_button("ol", "有序列表", "1."),
            tool_button("code", "行内代码", "&lt;/&gt;"),
            tool_button("codeblock", "代码块", "{ }"),
            ""
        ),
        tools3 = format!(
            "{}{}{}{}{}",
            tool_button("link", "链接 (Ctrl+K)", "🔗"),
            tool_button("image", "图片", "🖼"),
            tool_button("hr", "分割线", "—"),
            tool_button("table", "表格", "▦"),
            ""
        ),
    )
}

pub fn manage_body(posts: &[Post], counts: (i64, i64, i64), active: &str) -> String {
    let rows = posts.iter().map(manage_row).collect::<String>();
    let (all, published, draft) = counts;
    format!(
        r#"<div class="manage-page" data-page="manage">
  <div class="editor-head">
    <h1>文章管理</h1>
    <div class="editor-actions"><a class="btn-primary" href="/write">{icon_edit} 写文章</a></div>
  </div>
  <form class="manage-tabs" data-manage-tabs method="get" action="/manage">
    <button type="submit" name="status" value="all" class="{cls_all}">全部 <em data-count="all">{all}</em></button>
    <button type="submit" name="status" value="published" class="{cls_pub}">已发布 <em data-count="published">{published}</em></button>
    <button type="submit" name="status" value="draft" class="{cls_draft}">草稿 <em data-count="draft">{draft}</em></button>
    <input type="search" class="editor-input manage-search" name="q" data-manage-search placeholder="搜索标题或标签..." aria-label="搜索我的文章" value="">
  </form>
  <div class="manage-list" data-manage-list>{rows}</div>
  <p class="manage-empty" data-manage-empty hidden>还没有文章，<a href="/write">去写第一篇</a>。</p>
</div>"#,
        icon_edit = ICON_EDIT,
        cls_all = if active == "all" { "active" } else { "" },
        cls_pub = if active == "published" { "active" } else { "" },
        cls_draft = if active == "draft" { "active" } else { "" },
        all = all,
        published = published,
        draft = draft,
        rows = rows,
    )
}

fn manage_row(p: &Post) -> String {
    let pub_status = p.is_published();
    let tags = p
        .tags
        .iter()
        .map(|t| format!("<span class=\"manage-tag\">{}</span>", esc(t)))
        .collect::<String>();
    format!(
        "<div class=\"manage-item\" data-id=\"{id}\" data-status=\"{status}\" data-title=\"{title_attr}\" data-tags=\"{tags_attr}\" data-summary=\"{summary_attr}\" data-updated=\"{updated_iso}\">\n  <div class=\"manage-main\">\n    <a class=\"manage-title\" href=\"/preview/{id}\">{title}</a>\n    <div class=\"manage-meta\"><span class=\"badge {badge}\">{status_text}</span><span>更新于 {updated}</span>{tags}</div>\n    {summary}\n  </div>\n  <div class=\"manage-ops\">\n    <a class=\"op\" href=\"/preview/{id}\">查看</a>\n    <a class=\"op\" href=\"/write?id={id}\">编辑</a>\n    <button type=\"button\" class=\"op\" data-toggle>{toggle_text}</button>\n    <button type=\"button\" class=\"op danger\" data-del>删除</button>\n  </div>\n</div>",
        id = esc_attr(&p.id),
        status = esc_attr(&p.status),
        title_attr = esc_attr(&p.title),
        tags_attr = esc_attr(&p.tags.join(" ")),
        summary_attr = esc_attr(&p.summary),
        title = esc(&p.title),
        badge = if pub_status { "pub" } else { "draft" },
        status_text = if pub_status { "已发布" } else { "草稿" },
        updated = fmt_datetime(Some(&p.updated_at)),
        updated_iso = esc_attr(&p.updated_at),
        tags = tags,
        summary = if p.summary.is_empty() { String::new() } else { format!("<p class=\"manage-summary\">{}</p>", esc(&p.summary)) },
        toggle_text = if pub_status { "撤回为草稿" } else { "发布" },
    )
}

pub fn preview_body(post: &Post, rendered: &Rendered) -> String {
    format!(
        r#"<div class="view-page" data-page="view" data-post-id="{id}">
  <article class="post-detail">
    <a href="/manage" class="back-link">{icon_back}<span>返回文章管理</span></a>
    <h1 class="post-title">{title}</h1>
    <div class="post-info"><span>{author}</span><span class="dot">·</span><span>{date}</span><span class="dot">·</span><span>{status}</span></div>
    {summary}
    <div class="post-content">{html}</div>
    <div class="detail-tags">{tags}</div>
  </article>
</div>"#,
        id = esc_attr(&post.id),
        title = esc(&post.title),
        author = esc(&post.author.nickname),
        date = fmt_date(post.published_at.as_deref().or(Some(&post.updated_at))),
        status = if post.is_published() { "已发布" } else { "草稿" },
        summary = if post.summary.is_empty() { String::new() } else { format!("<p class=\"post-lead\">{}</p>", esc(&post.summary)) },
        html = rendered.html,
        tags = post.tags.iter().map(|t| format!("<span class=\"post-tag\">{}</span>", esc(t))).collect::<String>(),
        icon_back = ICON_ARROW_LEFT,
    )
}

pub fn error_body(status: u16, message: &str) -> String {
    format!(
        "<div class=\"content-col\"><div class=\"page-head\"><h1>{}</h1><p>{}</p></div><p><a class=\"btn-primary\" href=\"/\">返回首页</a></p></div>",
        status,
        esc(message)
    )
}

pub fn blog_posting_json_ld(post: &Post) -> String {
    let author = serde_json::json!({ "@type": "Person", "name": post.author.nickname });
    serde_json::json!({
        "@context": "https://schema.org",
        "@type": "BlogPosting",
        "headline": post.title,
        "description": post.summary,
        "datePublished": post.published_at,
        "dateModified": post.updated_at,
        "author": author,
        "mainEntityOfPage": format!("/posts/{}", post.slug)
    })
    .to_string()
}
