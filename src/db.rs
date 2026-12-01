use std::path::Path;
use std::sync::Mutex;

use rusqlite::types::Value as SqlValue;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use serde_json::Value;

use crate::models::{Author, Comment, FriendLink, Post, PostInput, SiteConfig, Tag, User};
use crate::util::{auto_summary, new_id, normalize_ts, now_iso, tag_slug, title_slug};

const SCHEMA: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS users (
  id TEXT PRIMARY KEY,
  nickname TEXT NOT NULL UNIQUE COLLATE NOCASE,
  email TEXT NOT NULL UNIQUE COLLATE NOCASE,
  password_hash TEXT NOT NULL,
  avatar TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS sessions (
  token TEXT PRIMARY KEY,
  user_id TEXT,
  csrf TEXT NOT NULL,
  expires_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS posts (
  id TEXT PRIMARY KEY,
  slug TEXT NOT NULL UNIQUE,
  title TEXT NOT NULL,
  summary TEXT NOT NULL DEFAULT '',
  content TEXT NOT NULL DEFAULT '',
  author_id TEXT NOT NULL DEFAULT '',
  author_name TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL CHECK(status IN ('draft','published')),
  views INTEGER NOT NULL DEFAULT 0,
  published_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  colors TEXT NOT NULL DEFAULT '[]',
  deleted INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_posts_status_date ON posts(status, published_at DESC);
CREATE TABLE IF NOT EXISTS tags (
  name TEXT PRIMARY KEY,
  slug TEXT NOT NULL UNIQUE
);
CREATE TABLE IF NOT EXISTS post_tags (
  post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
  tag_name TEXT NOT NULL REFERENCES tags(name) ON DELETE CASCADE,
  PRIMARY KEY (post_id, tag_name)
);
CREATE INDEX IF NOT EXISTS idx_post_tags_tag ON post_tags(tag_name);
CREATE TABLE IF NOT EXISTS comments (
  id TEXT PRIMARY KEY,
  post_slug TEXT NOT NULL,
  parent_id TEXT NOT NULL DEFAULT '',
  author_name TEXT NOT NULL,
  email TEXT NOT NULL DEFAULT '',
  website TEXT NOT NULL DEFAULT '',
  content TEXT NOT NULL,
  likes INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_comments_post ON comments(post_slug);
CREATE TABLE IF NOT EXISTS messages (
  id TEXT PRIMARY KEY,
  author_name TEXT NOT NULL,
  email TEXT NOT NULL DEFAULT '',
  content TEXT NOT NULL,
  created_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS friend_links (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  url TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  colors TEXT NOT NULL DEFAULT '[]',
  sort_order INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
"#;

pub struct Db {
    conn: Mutex<Connection>,
}

impl Db {
    pub fn open(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let conn = Connection::open(path)?;
        let db = Self { conn: Mutex::new(conn) };
        db.init()?;
        Ok(db)
    }

    fn init(&self) -> anyhow::Result<()> {
        let mut conn = self.conn.lock().unwrap();
        conn.execute_batch(SCHEMA)?;
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM posts", [], |r| r.get(0))?;
        if count == 0 {
            let seed: Value = serde_json::from_str(crate::seed_data::SEED_JSON)?;
            let tx = conn.transaction()?;
            for p in seed["posts"].as_array().unwrap_or(&vec![]) {
                let slug = p["slug"].as_str().unwrap_or("");
                let title = p["title"].as_str().unwrap_or("");
                let id = new_id("p");
                let colors = json_array_to_string(&p["colors"]);
                tx.execute(
                    "INSERT INTO posts (id,slug,title,summary,content,author_name,status,views,published_at,created_at,updated_at,colors)
                     VALUES (?1,?2,?3,?4,?5,?6,'published',?7,?8,?9,?10,?11)",
                    params![
                        id,
                        slug,
                        title,
                        p["summary"].as_str().unwrap_or(""),
                        p["content"].as_str().unwrap_or(""),
                        p["author"].as_str().unwrap_or("BlogMe Author"),
                        p["views"].as_i64().unwrap_or(0),
                        normalize_ts(p["publishedAt"].as_str().unwrap_or("")),
                        normalize_ts(p["publishedAt"].as_str().unwrap_or("")),
                        normalize_ts(p["publishedAt"].as_str().unwrap_or("")),
                        colors,
                    ],
                )?;
                for t in p["tags"].as_array().unwrap_or(&vec![]) {
                    if let Some(name) = t.as_str() {
                        add_tag(&tx, name)?;
                        tx.execute(
                            "INSERT OR IGNORE INTO post_tags (post_id,tag_name) VALUES (?1,?2)",
                            params![id, name],
                        )?;
                    }
                }
            }
            for t in seed["tags"].as_array().unwrap_or(&vec![]) {
                if let Some(name) = t["name"].as_str() {
                    let slug = t["slug"].as_str().unwrap_or("");
                    tx.execute(
                        "INSERT INTO tags (name,slug) VALUES (?1,?2) ON CONFLICT(name) DO UPDATE SET slug=excluded.slug",
                        params![name, slug],
                    )?;
                }
            }
            for (i, l) in seed["links"].as_array().unwrap_or(&vec![]).iter().enumerate() {
                tx.execute(
                    "INSERT INTO friend_links (id,name,url,description,colors,sort_order) VALUES (?1,?2,?3,?4,?5,?6)",
                    params![
                        new_id("l"),
                        l["name"].as_str().unwrap_or(""),
                        l["url"].as_str().unwrap_or(""),
                        l["description"].as_str().unwrap_or(""),
                        json_array_to_string(&l["colors"]),
                        i as i64,
                    ],
                )?;
            }
            if let Some(map) = seed["comments"].as_object() {
                for (slug, list) in map {
                    for c in list.as_array().unwrap_or(&vec![]) {
                        insert_comment_tree(&tx, slug, "", c)?;
                    }
                }
            }
            for m in seed["messages"].as_array().unwrap_or(&vec![]) {
                tx.execute(
                    "INSERT INTO messages (id,author_name,email,content,created_at) VALUES (?1,?2,'',?3,?4)",
                    params![
                        new_id("m"),
                        m["authorName"].as_str().unwrap_or(""),
                        m["content"].as_str().unwrap_or(""),
                        normalize_ts(m["createdAt"].as_str().unwrap_or("")),
                    ],
                )?;
            }
            tx.execute(
                "INSERT OR REPLACE INTO settings (key,value) VALUES ('about_content',?1)",
                params![seed["aboutMe"].as_str().unwrap_or("")],
            )?;
            tx.execute(
                "INSERT OR REPLACE INTO settings (key,value) VALUES ('site_name','BlogMe')",
                [],
            )?;
            // 个人资料默认值：已存在的设置不被覆盖，避免重新灌种子时丢掉用户修改过的资料。
            for (key, value) in [
                ("profile_name", "BlogMe Author"),
                ("contact", "hello@example.com"),
                ("github_url", "https://github.com/example"),
            ] {
                tx.execute(
                    "INSERT OR IGNORE INTO settings (key,value) VALUES (?1,?2)",
                    params![key, value],
                )?;
            }
            tx.commit()?;
        }
        Ok(())
    }

    // ---------- 文章 ----------

    pub fn list_posts(
        &self,
        tag: Option<&str>,
        q: Option<&str>,
        year: Option<i32>,
        page: i64,
        page_size: i64,
    ) -> anyhow::Result<(Vec<Post>, i64)> {
        let mut where_sql = String::from("deleted=0 AND status='published'");
        let mut args: Vec<SqlValue> = Vec::new();
        if let Some(tag) = tag.filter(|s| !s.is_empty()) {
            where_sql.push_str(" AND id IN (SELECT post_id FROM post_tags WHERE tag_name=?)");
            args.push(SqlValue::Text(tag.to_string()));
        }
        if let Some(q) = q.filter(|s| !s.is_empty()) {
            let idx = args.len() + 1;
            where_sql.push_str(&format!(
                " AND (title LIKE ?{idx} OR summary LIKE ?{idx} OR id IN (SELECT post_id FROM post_tags WHERE tag_name LIKE ?{idx}))"
            ));
            args.push(SqlValue::Text(format!("%{}%", q)));
        }
        if let Some(year) = year {
            where_sql.push_str(" AND substr(published_at,1,4)=?");
            args.push(SqlValue::Text(format!("{:04}", year)));
        }
        let conn = self.conn.lock().unwrap();
        let total: i64 = conn.query_row(
            &format!("SELECT COUNT(*) FROM posts WHERE {}", where_sql),
            params_from_iter(args.iter().cloned()),
            |r| r.get(0),
        )?;
        let mut query_args = args.clone();
        query_args.push(SqlValue::Integer(page_size));
        query_args.push(SqlValue::Integer((page - 1).max(0) * page_size));
        let mut stmt = conn.prepare(&format!(
            "SELECT * FROM posts WHERE {} ORDER BY published_at DESC, created_at DESC LIMIT ? OFFSET ?",
            where_sql
        ))?;
        let rows = stmt.query_map(params_from_iter(query_args), |r| post_from_row(r))?;
        let mut posts = Vec::new();
        for row in rows {
            let mut p = row?;
            p.tags = self.tags_of(&conn, &p.id)?;
            posts.push(p);
        }
        Ok((posts, total))
    }

    /// 游标分页（keyset）：取 (published_at, id) 严格小于游标位置的下一页已发布文章。
    /// 返回 (本页文章, 是否还有更多)。多查一条用于判断 has_more，避免额外 COUNT。
    pub fn list_posts_cursor(
        &self,
        q: Option<&str>,
        before_published: Option<&str>,
        before_id: Option<&str>,
        limit: i64,
    ) -> anyhow::Result<(Vec<Post>, bool)> {
        let mut where_sql = String::from("deleted=0 AND status='published'");
        let mut args: Vec<SqlValue> = Vec::new();
        let mut next_idx = 1usize;
        if let Some(q) = q.filter(|s| !s.is_empty()) {
            let idx = next_idx;
            where_sql.push_str(&format!(
                " AND (title LIKE ?{idx} OR summary LIKE ?{idx} OR id IN (SELECT post_id FROM post_tags WHERE tag_name LIKE ?{idx}))"
            ));
            args.push(SqlValue::Text(format!("%{}%", q)));
            next_idx += 1;
        }
        if let (Some(p), Some(id)) = (before_published.filter(|s| !s.is_empty()), before_id.filter(|s| !s.is_empty())) {
            let (idx_p, idx_id) = (next_idx, next_idx + 1);
            where_sql.push_str(&format!(
                " AND (published_at < ?{idx_p} OR (published_at = ?{idx_p} AND id < ?{idx_id}))"
            ));
            args.push(SqlValue::Text(p.to_string()));
            args.push(SqlValue::Text(id.to_string()));
            next_idx += 2;
        }
        let limit_idx = next_idx;
        let conn = self.conn.lock().unwrap();
        let mut query_args = args.clone();
        query_args.push(SqlValue::Integer(limit + 1));
        let mut stmt = conn.prepare(&format!(
            "SELECT * FROM posts WHERE {} ORDER BY published_at DESC, id DESC LIMIT ?{limit_idx}",
            where_sql
        ))?;
        let rows = stmt.query_map(params_from_iter(query_args), |r| post_from_row(r))?;
        let mut posts = Vec::new();
        for row in rows {
            let mut p = row?;
            p.tags = self.tags_of(&conn, &p.id)?;
            posts.push(p);
        }
        let has_more = posts.len() as i64 > limit;
        if has_more {
            posts.truncate(limit as usize);
        }
        Ok((posts, has_more))
    }

    pub fn recommend_posts(&self, limit: i64) -> anyhow::Result<Vec<Post>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT * FROM posts WHERE deleted=0 AND status='published' ORDER BY views DESC LIMIT ?",
        )?;
        let rows = stmt.query_map(params![limit], |r| post_from_row(r))?;
        let mut out = Vec::new();
        for row in rows {
            let mut p = row?;
            p.tags = self.tags_of(&conn, &p.id)?;
            out.push(p);
        }
        Ok(out)
    }

    pub fn post_by_slug(&self, slug: &str, include_draft: bool) -> anyhow::Result<Option<Post>> {
        let conn = self.conn.lock().unwrap();
        let sql = if include_draft {
            "SELECT * FROM posts WHERE slug=?1 AND deleted=0"
        } else {
            "SELECT * FROM posts WHERE slug=?1 AND deleted=0 AND status='published'"
        };
        let mut p: Option<Post> = conn
            .query_row(sql, params![slug], |r| post_from_row(r))
            .optional()?;
        if let Some(post) = p.as_mut() {
            post.tags = self.tags_of(&conn, &post.id)?;
        }
        Ok(p)
    }

    pub fn post_by_id(&self, id: &str) -> anyhow::Result<Option<Post>> {
        let conn = self.conn.lock().unwrap();
        let mut p: Option<Post> = conn
            .query_row("SELECT * FROM posts WHERE id=?1 AND deleted=0", params![id], |r| {
                post_from_row(r)
            })
            .optional()?;
        if let Some(post) = p.as_mut() {
            post.tags = self.tags_of(&conn, &post.id)?;
        }
        Ok(p)
    }

    pub fn neighbors(&self, slug: &str) -> anyhow::Result<(Option<Post>, Option<Post>)> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT * FROM posts WHERE deleted=0 AND status='published' ORDER BY published_at DESC, created_at DESC",
        )?;
        let all: Vec<Post> = stmt
            .query_map([], |r| post_from_row(r))?
            .filter_map(Result::ok)
            .collect();
        let Some(pos) = all.iter().position(|p| p.slug == slug) else {
            return Ok((None, None));
        };
        Ok((
            if pos > 0 { Some(all[pos - 1].clone()) } else { None },
            all.get(pos + 1).cloned(),
        ))
    }

    pub fn bump_view(&self, slug: &str) -> anyhow::Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE posts SET views=views+1 WHERE slug=?1 AND deleted=0 AND status='published'",
            params![slug],
        )?;
        Ok(())
    }

    fn tags_of(&self, conn: &Connection, post_id: &str) -> anyhow::Result<Vec<String>> {
        let mut stmt = conn.prepare(
            "SELECT tag_name FROM post_tags WHERE post_id=?1 ORDER BY rowid",
        )?;
        let tags = stmt
            .query_map(params![post_id], |r| r.get::<_, String>(0))?
            .filter_map(Result::ok)
            .collect();
        Ok(tags)
    }

    pub fn all_tags(&self) -> anyhow::Result<Vec<Tag>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT t.name, t.slug, COUNT(p.id) FROM tags t
             LEFT JOIN post_tags pt ON pt.tag_name=t.name
             LEFT JOIN posts p ON p.id=pt.post_id AND p.deleted=0 AND p.status='published'
             GROUP BY t.name ORDER BY COUNT(p.id) DESC, t.name",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Tag {
                name: r.get(0)?,
                slug: r.get(1)?,
                count: r.get(2)?,
            })
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn archives(&self) -> anyhow::Result<Vec<(i32, Vec<Post>)>> {
        let (posts, _) = self.list_posts(None, None, None, 1, 10000)?;
        let mut out: Vec<(i32, Vec<Post>)> = Vec::new();
        for p in posts {
            let year = p.published_at.as_deref().and_then(|s| s[..4.min(s.len())].parse::<i32>().ok()).unwrap_or(0);
            if let Some((_, list)) = out.iter_mut().find(|(y, _)| *y == year) {
                list.push(p);
            } else {
                out.push((year, vec![p]));
            }
        }
        Ok(out)
    }

    pub fn links(&self) -> anyhow::Result<Vec<FriendLink>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT name,url,description,colors FROM friend_links ORDER BY sort_order")?;
        let rows = stmt.query_map([], |r| {
            Ok(FriendLink {
                name: r.get(0)?,
                url: r.get(1)?,
                description: r.get(2)?,
                colors: parse_json_array(&r.get::<_, String>(3)?),
            })
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn site_config(&self) -> anyhow::Result<SiteConfig> {
        let conn = self.conn.lock().unwrap();
        let get = |key: &str, default: &str| -> String {
            conn.query_row("SELECT value FROM settings WHERE key=?1", params![key], |r| {
                r.get::<_, String>(0)
            })
            .unwrap_or_else(|_| default.to_string())
        };
        Ok(SiteConfig {
            site_name: get("site_name", "BlogMe"),
            about_content: get("about_content", ""),
            author: Author {
                id: "site".into(),
                nickname: get("profile_name", "BlogMe Author"),
                avatar: String::new(),
            },
            contact: get("contact", "hello@example.com"),
            github_url: get("github_url", "https://github.com/example"),
        })
    }

    /// 保存个人资料（昵称 / 联系方式 / GitHub / 个人介绍）。全部写入 settings 表，一次事务提交。
    pub fn update_profile(
        &self,
        nickname: &str,
        contact: &str,
        github_url: &str,
        about_content: &str,
    ) -> anyhow::Result<()> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        let values: [(&str, &str); 4] = [
            ("profile_name", nickname),
            ("contact", contact),
            ("github_url", github_url),
            ("about_content", about_content),
        ];
        for (key, value) in values {
            tx.execute(
                "INSERT INTO settings (key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                params![key, value],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    // ---------- 评论 / 留言 ----------

    pub fn comments_of(&self, slug: &str) -> anyhow::Result<Vec<Comment>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id,parent_id,author_name,email,website,content,likes,created_at FROM comments WHERE post_slug=?1 ORDER BY created_at",
        )?;
        let rows = stmt.query_map(params![slug], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                Comment {
                    id: r.get(0)?,
                    author_name: r.get(2)?,
                    email: r.get(3)?,
                    website: r.get(4)?,
                    content: r.get(5)?,
                    likes: r.get(6)?,
                    created_at: r.get(7)?,
                    replies: Vec::new(),
                },
            ))
        })?;
        let flat: Vec<(String, String, Comment)> = rows.filter_map(Result::ok).collect();
        let mut top = Vec::new();
        for (_, parent, comment) in flat {
            if parent.is_empty() {
                top.push(comment);
            } else if let Some(parent_comment) = find_comment_mut(&mut top, &parent) {
                parent_comment.replies.push(comment);
            } else {
                top.push(comment);
            }
        }
        // 保持与 seed 顺序一致：最新评论在前
        top.reverse();
        Ok(top)
    }

    pub fn add_comment(
        &self,
        slug: &str,
        parent_id: &str,
        author_name: &str,
        email: &str,
        website: &str,
        content: &str,
    ) -> anyhow::Result<Comment> {
        let comment = Comment {
            id: new_id("c"),
            author_name: author_name.to_string(),
            email: email.to_string(),
            website: website.to_string(),
            content: content.to_string(),
            likes: 0,
            created_at: now_iso(),
            replies: Vec::new(),
        };
        self.conn.lock().unwrap().execute(
            "INSERT INTO comments (id,post_slug,parent_id,author_name,email,website,content,likes,created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,0,?8)",
            params![
                comment.id,
                slug,
                parent_id,
                comment.author_name,
                comment.email,
                comment.website,
                comment.content,
                comment.created_at
            ],
        )?;
        Ok(comment)
    }

    pub fn comment_likes(&self, id: &str) -> anyhow::Result<Option<i64>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT likes FROM comments WHERE id=?1", params![id], |r| r.get(0))
            .optional()
            .map_err(Into::into)
    }

    pub fn like_comment(&self, id: &str) -> anyhow::Result<Option<i64>> {
        let conn = self.conn.lock().unwrap();
        let updated = conn.execute("UPDATE comments SET likes=likes+1 WHERE id=?1", params![id])?;
        if updated == 0 {
            return Ok(None);
        }
        let likes: i64 = conn.query_row("SELECT likes FROM comments WHERE id=?1", params![id], |r| r.get(0))?;
        Ok(Some(likes))
    }

    pub fn messages(&self) -> anyhow::Result<Vec<Comment>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id,author_name,email,content,created_at FROM messages ORDER BY created_at")?;
        let rows = stmt.query_map([], |r| {
            Ok(Comment {
                id: r.get(0)?,
                author_name: r.get(1)?,
                email: r.get(2)?,
                website: String::new(),
                content: r.get(3)?,
                likes: 0,
                created_at: r.get(4)?,
                replies: Vec::new(),
            })
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn add_message(&self, author_name: &str, email: &str, content: &str) -> anyhow::Result<()> {
        self.conn.lock().unwrap().execute(
            "INSERT INTO messages (id,author_name,email,content,created_at) VALUES (?1,?2,?3,?4,?5)",
            params![new_id("m"), author_name, email, content, now_iso()],
        )?;
        Ok(())
    }

    // ---------- 认证 ----------

    pub fn create_user(&self, nickname: &str, email: &str, password_hash: &str) -> anyhow::Result<User> {
        let user = User {
            id: new_id("u"),
            nickname: nickname.to_string(),
            email: email.to_string(),
            avatar: String::new(),
        };
        self.conn.lock().unwrap().execute(
            "INSERT INTO users (id,nickname,email,password_hash,avatar,created_at) VALUES (?1,?2,?3,?4,'',?5)",
            params![user.id, user.nickname, user.email, password_hash, now_iso()],
        )?;
        Ok(user)
    }

    pub fn user_by_account(&self, account: &str) -> anyhow::Result<Option<(User, String)>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id,nickname,email,avatar,password_hash FROM users WHERE nickname=?1 COLLATE NOCASE OR email=?1 COLLATE NOCASE",
            params![account],
            |r| {
                Ok((
                    User {
                        id: r.get(0)?,
                        nickname: r.get(1)?,
                        email: r.get(2)?,
                        avatar: r.get(3)?,
                    },
                    r.get(4)?,
                ))
            },
        )
        .optional()
        .map_err(Into::into)
    }

    pub fn user_by_id(&self, id: &str) -> anyhow::Result<Option<User>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id,nickname,email,avatar FROM users WHERE id=?1",
            params![id],
            |r| {
                Ok(User {
                    id: r.get(0)?,
                    nickname: r.get(1)?,
                    email: r.get(2)?,
                    avatar: r.get(3)?,
                })
            },
        )
        .optional()
        .map_err(Into::into)
    }

    pub fn create_session(&self, user_id: Option<&str>, seconds: i64) -> anyhow::Result<(String, String)> {
        let token = crate::util::random_token();
        let csrf = crate::util::random_token();
        self.conn.lock().unwrap().execute(
            "INSERT INTO sessions (token,user_id,csrf,expires_at) VALUES (?1,?2,?3,?4)",
            params![token, user_id, csrf, unix_now() + seconds],
        )?;
        Ok((token, csrf))
    }

    pub fn session_user(&self, token: &str) -> anyhow::Result<Option<User>> {
        // 注意：先释放 Mutex 再调用 user_by_id，否则同一线程重复加锁会死锁。
        let uid: Option<String> = {
            let conn = self.conn.lock().unwrap();
            conn.query_row(
                "SELECT user_id FROM sessions WHERE token=?1 AND expires_at>?2",
                params![token, unix_now()],
                |r| r.get(0),
            )
            .optional()?
            .flatten()
        };
        match uid {
            Some(id) => self.user_by_id(&id),
            None => Ok(None),
        }
    }

    pub fn session_csrf(&self, token: &str) -> anyhow::Result<Option<String>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT csrf FROM sessions WHERE token=?1 AND expires_at>?2",
            params![token, unix_now()],
            |r| r.get(0),
        )
        .optional()
        .map_err(Into::into)
    }

    pub fn delete_session(&self, token: &str) -> anyhow::Result<()> {
        self.conn.lock().unwrap().execute("DELETE FROM sessions WHERE token=?1", params![token])?;
        Ok(())
    }

    pub fn delete_expired_sessions(&self) -> anyhow::Result<()> {
        self.conn.lock().unwrap().execute(
            "DELETE FROM sessions WHERE expires_at<=?1",
            params![unix_now()],
        )?;
        Ok(())
    }

    // ---------- 我的文章 ----------

    pub fn my_posts(
        &self,
        user_id: &str,
        status: Option<&str>,
        q: Option<&str>,
        page: i64,
        page_size: i64,
    ) -> anyhow::Result<(Vec<Post>, i64, i64, i64, i64)> {
        let mut where_sql = String::from("author_id=?1 AND deleted=0");
        let mut args: Vec<SqlValue> = vec![SqlValue::Text(user_id.to_string())];
        if let Some(status) = status.filter(|s| !s.is_empty() && *s != "all") {
            where_sql.push_str(" AND status=?2");
            args.push(SqlValue::Text(status.to_string()));
        }
        if let Some(q) = q.filter(|s| !s.is_empty()) {
            let idx = args.len() + 1;
            where_sql.push_str(&format!(
                " AND (title LIKE ?{idx} OR summary LIKE ?{idx} OR id IN (SELECT post_id FROM post_tags WHERE tag_name LIKE ?{idx}))"
            ));
            args.push(SqlValue::Text(format!("%{}%", q)));
        }
        let conn = self.conn.lock().unwrap();
        let total: i64 = conn.query_row(
            &format!("SELECT COUNT(*) FROM posts WHERE {}", where_sql),
            params_from_iter(args.iter().cloned()),
            |r| r.get(0),
        )?;
        let mut query_args = args.clone();
        query_args.push(SqlValue::Integer(page_size));
        query_args.push(SqlValue::Integer((page - 1).max(0) * page_size));
        let mut stmt = conn.prepare(&format!(
            "SELECT * FROM posts WHERE {} ORDER BY updated_at DESC LIMIT ? OFFSET ?",
            where_sql
        ))?;
        let rows = stmt.query_map(params_from_iter(query_args), |r| post_from_row(r))?;
        let mut posts = Vec::new();
        for row in rows {
            let mut p = row?;
            p.tags = self.tags_of(&conn, &p.id)?;
            posts.push(p);
        }
        let count_all: i64 = conn.query_row(
            "SELECT COUNT(*) FROM posts WHERE author_id=?1 AND deleted=0",
            params![user_id],
            |r| r.get(0),
        )?;
        let count_pub: i64 = conn.query_row(
            "SELECT COUNT(*) FROM posts WHERE author_id=?1 AND deleted=0 AND status='published'",
            params![user_id],
            |r| r.get(0),
        )?;
        Ok((posts, total, count_all, count_pub, count_all - count_pub))
    }

    pub fn my_post(&self, user_id: &str, id: &str) -> anyhow::Result<Option<Post>> {
        let conn = self.conn.lock().unwrap();
        let mut p: Option<Post> = conn
            .query_row(
                "SELECT * FROM posts WHERE id=?1 AND author_id=?2 AND deleted=0",
                params![id, user_id],
                |r| post_from_row(r),
            )
            .optional()?;
        if let Some(post) = p.as_mut() {
            post.tags = self.tags_of(&conn, &post.id)?;
        }
        Ok(p)
    }

    pub fn create_post(&self, user: &User, input: &PostInput) -> anyhow::Result<Post> {
        let slug = self.unique_slug(&title_slug(&input.title))?;
        let now = now_iso();
        let id = new_id("p");
        let summary = if input.summary.is_empty() {
            auto_summary(&input.content)
        } else {
            input.summary.clone()
        };
        let published_at = if input.status == "published" {
            Some(now.clone())
        } else {
            None
        };
        {
            let conn = self.conn.lock().unwrap();
            conn.execute(
                "INSERT INTO posts (id,slug,title,summary,content,author_id,author_name,status,views,published_at,created_at,updated_at,colors)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,0,?9,?10,?10,'[]')",
                params![
                    id,
                    slug,
                    input.title,
                    summary,
                    input.content,
                    user.id,
                    user.nickname,
                    input.status,
                    published_at,
                    now,
                ],
            )?;
            self.replace_tags(&conn, &id, &input.tags)?;
        }
        Ok(self.post_by_id(&id)?.expect("刚创建的文章必须存在"))
    }

    pub fn update_post(
        &self,
        user_id: &str,
        id: &str,
        input: &PostInput,
        expected_updated_at: Option<&str>,
    ) -> anyhow::Result<Option<Post>> {
        {
            let conn = self.conn.lock().unwrap();
            let current: Option<(String, Option<String>)> = conn
                .query_row(
                    "SELECT status,updated_at FROM posts WHERE id=?1 AND author_id=?2 AND deleted=0",
                    params![id, user_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let Some((old_status, old_updated)) = current else {
                return Ok(None);
            };
            if let Some(expected) = expected_updated_at {
                if Some(expected) != old_updated.as_deref() {
                    return Err(anyhow::anyhow!("CONFLICT"));
                }
            }
            let summary = if input.summary.is_empty() {
                auto_summary(&input.content)
            } else {
                input.summary.clone()
            };
            let published_at = if input.status == "published" {
                let existing: Option<String> = conn
                    .query_row("SELECT published_at FROM posts WHERE id=?1", params![id], |r| r.get(0))?;
                existing.or_else(|| Some(now_iso()))
            } else {
                let existing: Option<String> = conn
                    .query_row("SELECT published_at FROM posts WHERE id=?1", params![id], |r| r.get(0))?;
                if old_status == "published" { existing } else { None }
            };
            let now = now_iso();
            conn.execute(
                "UPDATE posts SET title=?1,summary=?2,content=?3,status=?4,published_at=?5,updated_at=?6 WHERE id=?7",
                params![input.title, summary, input.content, input.status, published_at, now, id],
            )?;
            self.replace_tags(&conn, id, &input.tags)?;
        }
        Ok(self.post_by_id(id)?)
    }

    pub fn set_status(&self, user_id: &str, id: &str, status: &str) -> anyhow::Result<bool> {
        let conn = self.conn.lock().unwrap();
        let published_at: Option<String> = conn
            .query_row(
                "SELECT published_at FROM posts WHERE id=?1 AND author_id=?2 AND deleted=0",
                params![id, user_id],
                |r| r.get(0),
            )
            .optional()?
            .flatten();
        let published_at = if status == "published" {
            published_at.or_else(|| Some(now_iso()))
        } else {
            published_at
        };
        let n = conn.execute(
            "UPDATE posts SET status=?1,published_at=?2,updated_at=?3 WHERE id=?4 AND author_id=?5 AND deleted=0",
            params![status, published_at, now_iso(), id, user_id],
        )?;
        Ok(n > 0)
    }

    pub fn soft_delete(&self, user_id: &str, id: &str) -> anyhow::Result<bool> {
        let conn = self.conn.lock().unwrap();
        let n = conn.execute(
            "UPDATE posts SET deleted=1,updated_at=?1 WHERE id=?2 AND author_id=?3 AND deleted=0",
            params![now_iso(), id, user_id],
        )?;
        Ok(n > 0)
    }

    fn unique_slug(&self, base: &str) -> anyhow::Result<String> {
        let conn = self.conn.lock().unwrap();
        let mut slug = base.to_string();
        let mut n = 2;
        while conn
            .query_row("SELECT 1 FROM posts WHERE slug=?1", params![slug], |_| Ok(()))
            .optional()?
            .is_some()
        {
            slug = format!("{}-{}", base, n);
            n += 1;
        }
        Ok(slug)
    }

    fn replace_tags(&self, conn: &Connection, post_id: &str, tags: &[String]) -> anyhow::Result<()> {
        conn.execute("DELETE FROM post_tags WHERE post_id=?1", params![post_id])?;
        let known: Vec<(String, String)> = conn
            .prepare("SELECT name,slug FROM tags")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .filter_map(Result::ok)
            .collect();
        for tag in tags {
            add_tag(conn, tag)?;
            let _ = tag_slug(tag, &known);
            conn.execute(
                "INSERT OR IGNORE INTO post_tags (post_id,tag_name) VALUES (?1,?2)",
                params![post_id, tag],
            )?;
        }
        Ok(())
    }
}

fn add_tag(conn: &Connection, name: &str) -> anyhow::Result<()> {
    let known: Vec<(String, String)> = conn
        .prepare("SELECT name,slug FROM tags")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .filter_map(Result::ok)
        .collect();
    let slug = tag_slug(name, &known);
    conn.execute(
        "INSERT OR IGNORE INTO tags (name,slug) VALUES (?1,?2)",
        params![name, slug],
    )?;
    Ok(())
}

fn insert_comment_tree(tx: &rusqlite::Transaction, slug: &str, parent: &str, c: &Value) -> anyhow::Result<()> {
    let id = new_id("c");
    tx.execute(
        "INSERT INTO comments (id,post_slug,parent_id,author_name,email,website,content,likes,created_at)
         VALUES (?1,?2,?3,?4,'','',?5,?6,?7)",
        params![
            id,
            slug,
            parent,
            c["authorName"].as_str().unwrap_or("访客"),
            c["content"].as_str().unwrap_or(""),
            c["likes"].as_i64().unwrap_or(0),
            normalize_ts(c["createdAt"].as_str().unwrap_or("")),
        ],
    )?;
    for reply in c["replies"].as_array().unwrap_or(&vec![]) {
        insert_comment_tree(tx, slug, &id, reply)?;
    }
    Ok(())
}

fn find_comment_mut<'a>(list: &'a mut [Comment], id: &str) -> Option<&'a mut Comment> {
    for c in list.iter_mut() {
        if c.id == id {
            return Some(c);
        }
        if let Some(found) = find_comment_mut(&mut c.replies, id) {
            return Some(found);
        }
    }
    None
}

fn post_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Post> {
    let colors: String = row.get("colors")?;
    Ok(Post {
        id: row.get("id")?,
        slug: row.get("slug")?,
        title: row.get("title")?,
        summary: row.get("summary")?,
        content: row.get("content")?,
        author: Author {
            id: row.get("author_id")?,
            nickname: row.get("author_name")?,
            avatar: String::new(),
        },
        tags: Vec::new(),
        status: row.get("status")?,
        views: row.get("views")?,
        published_at: row.get("published_at")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
        colors: parse_json_array(&colors),
    })
}

fn json_array_to_string(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "[]".into())
}

fn parse_json_array(s: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(s).unwrap_or_default()
}

fn unix_now() -> i64 {
    chrono::Utc::now().timestamp()
}
