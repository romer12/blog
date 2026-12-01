use chrono::{DateTime, Datelike, NaiveDate, Timelike, TimeZone, Utc};
use rand::RngCore;
use serde_json::{json, Value};

pub fn esc(s: impl AsRef<str>) -> String {
    String::from(s.as_ref())
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn esc_attr(s: impl AsRef<str>) -> String {
    esc(s).replace('"', "&#34;")
}

pub fn now_iso() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub fn unix_now() -> i64 {
    Utc::now().timestamp()
}

/// 兼容 site-data.js 里的 `2026-11-20` / `2026-11-25T11:10:00`。
pub fn normalize_ts(s: &str) -> String {
    if s.len() == 10 {
        format!("{}T00:00:00Z", s)
    } else if !s.ends_with('Z') && !s.contains('+') {
        format!("{}Z", s)
    } else {
        s.to_string()
    }
}

fn parse_time(s: &str) -> Option<DateTime<Utc>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Utc));
    }
    if s.len() >= 10 {
        if let Ok(d) = NaiveDate::parse_from_str(&s[..10], "%Y-%m-%d") {
            return Some(Utc.from_utc_datetime(&d.and_hms_opt(0, 0, 0)?));
        }
    }
    None
}

pub fn fmt_date(s: Option<&str>) -> String {
    let Some(s) = s else { return String::new() };
    match parse_time(s) {
        Some(d) => format!("{}年{:02}月{:02}日", d.year(), d.month(), d.day()),
        None => s.to_string(),
    }
}

pub fn fmt_datetime(s: Option<&str>) -> String {
    let Some(s) = s else { return String::new() };
    match parse_time(s) {
        Some(d) => format!(
            "{}-{:02}-{:02} {:02}:{:02}",
            d.year(),
            d.month(),
            d.day(),
            d.hour(),
            d.minute()
        ),
        None => s.to_string(),
    }
}

pub fn relative_time(s: &str) -> String {
    let Some(d) = parse_time(s) else { return s.to_string() };
    let mins = (Utc::now() - d).num_minutes();
    if mins < 1 {
        "刚刚".into()
    } else if mins < 60 {
        format!("{}分钟前", mins)
    } else if mins < 60 * 24 {
        format!("{}小时前", mins / 60)
    } else if mins < 60 * 24 * 30 {
        format!("{}天前", mins / (60 * 24))
    } else {
        fmt_date(Some(s))
    }
}

pub fn initial(name: &str) -> String {
    esc(name.trim().chars().next().unwrap_or('?').to_string())
}

/// 与 build-site.mjs / app.js 的 avatarColor 保持完全一致的算法。
pub fn avatar_color(name: &str) -> String {
    let palette = [
        "#F97316", "#8B5CF6", "#0EA5E9", "#10B981", "#F43F5E", "#6366F1",
    ];
    let mut h: i64 = 0;
    for ch in name.chars() {
        h = h.wrapping_mul(31).wrapping_add(ch as i64);
    }
    palette[h.unsigned_abs() as usize % palette.len()].to_string()
}

/// 与 build-site.mjs 的 tagSlug hash 兜底一致。
pub fn tag_slug(name: &str, known: &[(String, String)]) -> String {
    if let Some((_, slug)) = known.iter().find(|(n, _)| n == name) {
        return slug.clone();
    }
    let ascii: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let ascii = ascii.trim_matches('-').replace("--", "-");
    if !ascii.is_empty() {
        return ascii;
    }
    let mut h: u32 = 7;
    for ch in name.chars() {
        h = h.wrapping_mul(31).wrapping_add(ch as u32);
    }
    format!("tag-{}", radix36(h as u64))
}

fn radix36(mut n: u64) -> String {
    if n == 0 {
        return "0".into();
    }
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    while n > 0 {
        out.push(digits[(n % 36) as usize] as char);
        n /= 36;
    }
    out.iter().rev().collect()
}

pub fn title_slug(title: &str) -> String {
    let ascii: String = title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let ascii = ascii.trim_matches('-').replace("--", "-");
    if !ascii.is_empty() {
        return ascii;
    }
    let mut h: u32 = 7;
    for ch in title.chars() {
        h = h.wrapping_mul(31).wrapping_add(ch as u32);
    }
    format!("post-{}", radix36(h as u64))
}

pub fn new_id(prefix: &str) -> String {
    let mut bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut bytes);
    format!("{}{}", prefix, hex::encode(bytes))
}

pub fn random_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn ok(data: Value) -> Value {
    json!({ "code": 0, "message": "", "data": data })
}

pub fn auto_summary(src: &str) -> String {
    // 与 editor.js 的 autoSummary 等价：去代码块 / 图片 / 链接 / Markdown 符号后取前 120 字。
    let mut out = String::new();
    let mut in_fence = false;
    for line in src.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        out.push_str(line);
        out.push(' ');
    }
    let mut clean = String::new();
    let chars: Vec<char> = out.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '!' && i + 1 < chars.len() && chars[i + 1] == '[' {
            while i < chars.len() && chars[i] != ')' {
                i += 1;
            }
            i += 1;
            continue;
        }
        if chars[i] == '[' {
            while i < chars.len() && chars[i] != ']' {
                i += 1;
            }
            i += 1;
            if i < chars.len() && chars[i] == '(' {
                while i < chars.len() && chars[i] != ')' {
                    i += 1;
                }
            }
            i += 1;
            continue;
        }
        if !matches!(chars[i], '#' | '>' | '*' | '_' | '`' | '~' | '|' | '-') {
            clean.push(chars[i]);
        }
        i += 1;
    }
    clean.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect()
}

pub fn safe_redirect(path: &str, fallback: &str) -> String {
    if path.starts_with('/') && !path.starts_with("//") && !path.contains('\\') && !path.contains("://") {
        path.to_string()
    } else {
        fallback.to_string()
    }
}
