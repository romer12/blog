use std::path::PathBuf;
use std::sync::Arc;

use poster::captcha::{Answer, CaptchaManager, CaptchaResult};
use poster::config::{self, PosterConfig};
use serde::{Deserialize, Serialize};

use crate::config::CaptchaConfig;

/// 前端随登录/注册请求一并提交的验证码答案（二次校验）。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CaptchaSolution {
    pub key: String,
    pub answer: Answer,
}

/// 可复用的图形验证码：基于 poster-rust，支持文字点选与滑块拼图。
/// 登录、注册及其他模块共用同一实例：issue() 签发挑战，verify() 校验答案。
#[derive(Clone)]
pub struct BehaviorCaptcha {
    enabled: bool,
    random_type: bool,
    fixed_type: String,
    manager: Arc<CaptchaManager>,
}

impl BehaviorCaptcha {
    pub fn new(config: &CaptchaConfig) -> anyhow::Result<Self> {
        let mut poster_cfg = PosterConfig::default();
        poster_cfg.captcha.ttl_secs = config.ttl_secs;
        poster_cfg.captcha.max_attempts = config.max_attempts;
        if !config.file_path.is_empty() {
            poster_cfg.captcha.file_path = Some(PathBuf::from(&config.file_path));
        }
        // 全局配置进程级设置一次；CaptchaManager::new 据此选择内存/文件存储。
        config::set_global(poster_cfg).map_err(|e| anyhow::anyhow!("验证码配置无效: {}", e))?;
        let manager = CaptchaManager::new().map_err(|e| anyhow::anyhow!("验证码初始化失败: {}", e))?;
        manager.probe().map_err(|e| anyhow::anyhow!("验证码存储不可用: {}", e))?;

        let kind = config.captcha_type.trim().to_lowercase();
        let random_type = kind == "random" || kind.is_empty();
        let fixed_type = if random_type { String::new() } else { kind };
        Ok(Self {
            enabled: config.enabled,
            random_type,
            fixed_type,
            manager: Arc::new(manager),
        })
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// 签发一个挑战。random 时只在点选/滑块之间随机（不含旋转）。
    pub fn issue(&self) -> anyhow::Result<CaptchaResult> {
        let kind = if self.random_type {
            if rand::random::<bool>() { "click" } else { "slider" }
        } else {
            self.fixed_type.as_str()
        };
        self.manager
            .create(Some(kind))
            .and_then(|b| b.generate())
            .map_err(|e| anyhow::anyhow!("生成验证码失败: {}", e))
    }

    /// 校验答案。identity 传客户端 IP，用于跨 key 限流。
    pub fn verify(&self, solution: &CaptchaSolution, identity: &str) -> Result<bool, String> {
        self.manager
            .verify_as(&solution.key, solution.answer.clone(), identity)
            .map_err(|e| format!("验证码校验失败: {}", e))
    }
}
