use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use axum::http::HeaderMap;
use password_hash::phc::PasswordHash;

use crate::db::Db;
use crate::models::User;
use crate::util::unix_now;

pub struct Security {
    db: Arc<Db>,
    nonces: Mutex<HashMap<String, i64>>,
    attempts: Mutex<HashMap<String, (i64, i64)>>,
    views: Mutex<HashMap<String, i64>>,
}

#[derive(Clone, Debug)]
pub struct SessionCtx {
    pub token: String,
    pub csrf: String,
    pub user: Option<User>,
    pub is_new: bool,
}

impl Security {
    pub fn new(db: Arc<Db>) -> Self {
        Self {
            db,
            nonces: Mutex::new(HashMap::new()),
            attempts: Mutex::new(HashMap::new()),
            views: Mutex::new(HashMap::new()),
        }
    }

    pub fn hash_password(password: &str) -> anyhow::Result<String> {
        // password-hash 0.6 自动使用 getrandom 生成随机盐，输出 argon2id PHC 字符串。
        let hash = Argon2::default()
            .hash_password(password.as_bytes())
            .map_err(|e| anyhow::anyhow!("密码哈希失败: {}", e))?;
        Ok(hash.to_string())
    }

    pub fn verify_password(password: &str, hash: &str) -> bool {
        PasswordHash::new(hash)
            .ok()
            .is_some_and(|parsed| Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok())
    }

    pub fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
        let raw = headers.get(axum::http::header::COOKIE)?.to_str().ok()?;
        for part in raw.split(';') {
            let part = part.trim();
            if let Some((k, v)) = part.split_once('=') {
                if k == name {
                    return Some(v.to_string());
                }
            }
        }
        None
    }

    /// 页面渲染时确保有会话：未登录访客也拿到匿名 session 与 CSRF token。
    pub fn ensure_session(&self, headers: &HeaderMap) -> anyhow::Result<SessionCtx> {
        if let Some(token) = Self::cookie_value(headers, "blogme_sid") {
            if let Some(csrf) = self.db.session_csrf(&token)? {
                let user = self.db.session_user(&token)?;
                return Ok(SessionCtx { token, csrf, user, is_new: false });
            }
        }
        let (token, csrf) = self.db.create_session(None, 60 * 60 * 24 * 7)?;
        Ok(SessionCtx { token, csrf, user: None, is_new: true })
    }

    /// 登录成功后把匿名会话升级为登录会话（重新签发 token）。
    pub fn login_session(&self, old: Option<&str>, user_id: &str) -> anyhow::Result<(String, String)> {
        if let Some(token) = old {
            let _ = self.db.delete_session(token);
        }
        self.db.create_session(Some(user_id), 60 * 60 * 24 * 7)
    }

    pub fn logout(&self, token: &str) -> anyhow::Result<()> {
        self.db.delete_session(token)
    }

    pub fn set_cookie(token: &str, max_age: i64, secure: bool) -> String {
        format!(
            "blogme_sid={}; HttpOnly; SameSite=Lax;{} Path=/; Max-Age={}",
            token,
            if secure { " Secure;" } else { "" },
            max_age
        )
    }

    pub fn clear_cookie() -> String {
        "blogme_sid=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0".to_string()
    }

    /// 仅校验 CSRF（无 JS 表单提交使用）。
    pub fn check_csrf(&self, headers: &HeaderMap, csrf: &str, form_csrf: Option<&str>) -> Result<(), &'static str> {
        let supplied = headers
            .get("x-csrf-token")
            .and_then(|v| v.to_str().ok())
            .or(form_csrf)
            .unwrap_or("");
        if supplied != csrf {
            return Err("CSRF 校验失败");
        }
        Ok(())
    }

    /// 写请求校验：CSRF + 时间戳（±5 分钟）+ nonce 短期去重。
    pub fn check_write(&self, headers: &HeaderMap, csrf: &str, form_csrf: Option<&str>) -> Result<(), &'static str> {
        self.check_csrf(headers, csrf, form_csrf)?;
        let ts = headers
            .get("x-timestamp")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(0);
        if (ts - unix_now()).abs() > 300 {
            return Err("请求已过期");
        }
        let nonce = headers
            .get("x-nonce")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if nonce.is_empty() {
            return Err("缺少请求 nonce");
        }
        let mut nonces = self.nonces.lock().unwrap();
        nonces.retain(|_, expires| *expires > unix_now());
        if nonces.contains_key(nonce) {
            return Err("重复请求");
        }
        nonces.insert(nonce.to_string(), unix_now() + 300);
        Ok(())
    }

    pub fn rate_limit(&self, key: &str, max: i64) -> bool {
        let mut map = self.attempts.lock().unwrap();
        let now = unix_now();
        // 定期清理过期窗口，防止键随 IP/账号组合无限增长（内存耗尽）
        map.retain(|_, (_, window)| now - *window < 120);
        let entry = map.entry(key.to_string()).or_insert((0, now));
        if now - entry.1 >= 60 {
            *entry = (0, now);
        }
        entry.0 += 1;
        entry.0 <= max
    }

    pub fn mark_view(&self, key: &str) -> bool {
        let mut map = self.views.lock().unwrap();
        let now = unix_now();
        map.retain(|_, expires| *expires > now);
        if map.contains_key(key) {
            return false;
        }
        map.insert(key.to_string(), now + 300);
        true
    }
}

/// 客户端身份标识：默认使用 TCP 对端地址（无法伪造）；
/// 仅当配置 trust_proxy=true（部署在可信反代后）才采信 XFF/X-Real-IP，
/// 否则攻击者可伪造该头绕过登录/评论限流与验证码身份限制。
pub fn client_ip(trust_proxy: bool, headers: &HeaderMap, peer: std::net::IpAddr) -> String {
    if trust_proxy {
        if let Some(ip) = headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split(',').next())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| headers.get("x-real-ip").and_then(|v| v.to_str().ok()))
        {
            return ip.to_string();
        }
    }
    peer.to_string()
}
