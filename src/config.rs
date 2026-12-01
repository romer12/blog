use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Config {
    pub server: ServerConfig,
    pub auth: AuthConfig,
    pub captcha: CaptchaConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            auth: AuthConfig::default(),
            captcha: CaptchaConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    /// 是否信任 X-Forwarded-For / X-Real-IP 头（部署在可信反向代理之后才开启）。
    /// 关闭时限流/验证码身份直接使用真实连接地址，防止伪造 XFF 绕过限流。
    pub trust_proxy: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self { host: "0.0.0.0".into(), port: 3000, trust_proxy: false }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AuthConfig {
    pub allow_registration: bool,
    /// HTTPS 部署时开启：会话 Cookie 追加 Secure 标志（仅经 HTTPS 传输）。
    pub secure_cookie: bool,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self { allow_registration: true, secure_cookie: false }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct CaptchaConfig {
    /// 是否启用验证码
    pub enabled: bool,
    /// 验证码类型：click（点选）/ slider（滑块）/ random（两者随机切换）
    pub captcha_type: String,
    /// 挑战有效期（秒）
    pub ttl_secs: u64,
    /// 同一挑战最多校验次数
    pub max_attempts: u32,
    /// 文件存储目录（留空则内存存储）；单机多进程可指定同一目录共享
    pub file_path: String,
}

impl Default for CaptchaConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            captcha_type: "random".into(),
            ttl_secs: 300,
            max_attempts: 3,
            file_path: String::new(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        anyhow::ensure!(path.exists(), "配置文件不存在: {}", path.display());
        let text = fs::read_to_string(path)
            .with_context(|| format!("读取配置文件失败: {}", path.display()))?;
        Self::parse(&text).with_context(|| format!("解析配置文件失败: {}", path.display()))
    }

    /// 从字符串解析配置（内嵌生产配置用）。
    pub fn parse(text: &str) -> Result<Self> {
        toml::from_str(text).context("解析配置文件失败")
    }
}
