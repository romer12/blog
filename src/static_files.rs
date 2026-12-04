use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// 内嵌静态资源：单二进制部署用（服务器上没有 static/ 目录时生效）。
const EMBEDDED_ASSETS: &[(&str, &[u8])] = &[
    ("api.js", include_bytes!("../static/assets/api.js")),
    ("app.js", include_bytes!("../static/assets/app.js")),
    ("captcha.js", include_bytes!("../static/assets/captcha.js")),
    ("dandelion.js", include_bytes!("../static/assets/dandelion.js")),
    ("editor.js", include_bytes!("../static/assets/editor.js")),
    ("highlight.css", include_bytes!("../static/assets/highlight.css")),
    ("markdown-it.min.js", include_bytes!("../static/assets/markdown-it.min.js")),
    ("style.css", include_bytes!("../static/assets/style.css")),
];

pub struct Assets {
    /// 逻辑文件名 -> 带 hash 的 URL，模板通过它引用资源。
    pub map: HashMap<String, String>,
    cache_dir: PathBuf,
    source_dir: PathBuf,
    /// 内嵌模式下的内容表：文件名（原始名或带 hash 名）-> (内容, 扩展名)
    embedded: HashMap<String, (&'static [u8], &'static str)>,
}

impl Assets {
    pub fn load(root: &Path) -> anyhow::Result<Self> {
        let source_dir = root.join("static/assets");
        let cache_dir = root.join(".static-cache/assets");
        let mut embedded = HashMap::new();

        // 磁盘上存在静态资源目录 -> 开发模式（改 js/css 无需重编译）；
        // 否则使用编译期内嵌资源 -> 单二进制部署模式。
        let has_disk = source_dir.is_dir()
            && fs::read_dir(&source_dir)?.any(|e| {
                e.ok().is_some_and(|e| {
                    e.path().extension().and_then(|x| x.to_str()).is_some_and(|x| x == "js" || x == "css")
                })
            });

        let mut map = HashMap::new();
        if has_disk {
            fs::create_dir_all(&cache_dir)?;
            for entry in fs::read_dir(&source_dir)? {
                let entry = entry?;
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                if ext != "css" && ext != "js" {
                    continue;
                }
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string();
                let bytes = fs::read(&path)?;
                let digest = Sha256::digest(&bytes);
                let hash: String = hex::encode(digest).chars().take(10).collect();
                let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                let hashed_name = format!("{}.{}.{}", stem, hash, ext);
                fs::write(cache_dir.join(&hashed_name), &bytes)?;
                map.insert(name, format!("/static/assets/{}", hashed_name));
            }
        } else {
            for (name, bytes) in EMBEDDED_ASSETS {
                let digest = Sha256::digest(bytes);
                let hash: String = hex::encode(digest).chars().take(10).collect();
                let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
                let ext = name.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
                let hashed_name = format!("{}.{}.{}", stem, hash, ext);
                map.insert(name.to_string(), format!("/static/assets/{}", hashed_name));
                embedded.insert(name.to_string(), (*bytes, ext));
                embedded.insert(hashed_name, (*bytes, ext));
            }
        }
        Ok(Self { map, cache_dir, source_dir, embedded })
    }

    /// path 为 /static/ 之后的路径；返回 (文件内容, MIME, 是否 immutable)。
    pub fn serve(&self, path: &str) -> Option<(Vec<u8>, &'static str, bool)> {
        if path.is_empty() || path.contains("..") || path.contains('\\') || path.starts_with('/') {
            return None;
        }
        let filename = Path::new(path).file_name()?.to_str()?;
        if !filename.starts_with("assets/") && !path.starts_with("assets/") {
            return None;
        }
        let base = Path::new(path).file_name()?.to_str()?;
        let immutable = base.rsplit_once('.').is_some_and(|(stem, _)| {
            let parts: Vec<&str> = stem.split('.').collect();
            parts.len() >= 2 && parts[parts.len() - 1].len() == 10
        });

        // 内嵌模式：直接从内存返回
        if let Some((bytes, ext)) = self.embedded.get(base) {
            return Some((bytes.to_vec(), mime_of(ext), immutable));
        }

        let file = if immutable {
            self.cache_dir.join(base)
        } else {
            self.source_dir.join(base)
        };
        let bytes = fs::read(file).ok()?;
        let mime = mime_of(base.rsplit_once('.').map(|(_, ext)| ext).unwrap_or(""));
        Some((bytes, mime, immutable))
    }
}

fn mime_of(ext: &str) -> &'static str {
    match ext {
        "css" => "text/css; charset=utf-8",
        "js" => "application/javascript; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "json" => "application/json; charset=utf-8",
        _ => "application/octet-stream",
    }
}
