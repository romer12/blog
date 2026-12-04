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
        let mut result = self
            .manager
            .create(Some(kind))
            .and_then(|b| b.generate())
            .map_err(|e| anyhow::anyhow!("生成验证码失败: {}", e))?;
        // poster 只回传拼图块图片与尺寸，答案里的 x/y 留在服务端，前端拿不到纵坐标，
        // 只能把拼图块画在左上角 (0,0)——缺口在画面中间时就完全对不上。
        // 这里按生成规则反推出缺口的 y，作为额外字段补回前端（真正的答案 x 仍然不下发）。
        if result.captcha_type == "slider" {
            if let Some(y) = puzzle_gap_y(&result) {
                if let Some(extra) = result.extra.as_object_mut() {
                    extra.insert("puzzle_y".into(), y.into());
                }
            }
        }
        Ok(result)
    }

    /// 校验答案。identity 传客户端 IP，用于跨 key 限流。
    pub fn verify(&self, solution: &CaptchaSolution, identity: &str) -> Result<bool, String> {
        self.manager
            .verify_as(&solution.key, solution.answer.clone(), identity)
            .map_err(|e| format!("验证码校验失败: {}", e))
    }
}

// ---------- 缺口定位 ----------
//
// poster 的滑块挑战只回传「拼图块图片 + 尺寸」，答案里的 x/y 存在服务端，
// 前端因此只知道横向要拖多远、不知道拼图块该摆在哪个高度，只能贴在左上角 (0,0)；
// 缺口在画面中间时，拼图块与缺口纵向错开，看起来就像「坏了」。
//
// 生成规则是确定的：缺口处的像素 = 原图 × (1 - 0x40/255) ≈ 0.749，
// 而拼图块正是缺口处的原图裁剪。噪点（同样是 #00000040）可能压在同一处，
// 所以实际比例是 0.749^k（k ≥ 1，k 由该点被几层噪点盖住决定）。
//
// 做法：把拼图块滑过整幅背景，对每个采样点按亮度比例反推 k，
// 累加「按 0.749^k 压暗后与背景的绝对差」；差最小的位置就是缺口。
// 用绝对差而不是「比例是否落在某区间」，是因为背景本身是半透明圆形叠加，
// 大片区域亮度相近，只有真正的缺口能做到逐像素吻合。

/// 采样点上限：够定位即可，再多只是白算。
const SAMPLE_LIMIT: usize = 200;
/// 缺口压暗一次后的亮度比例（#00000040，alpha = 64/255）。
const GAP_DARKEN: f32 = 1.0 - 64.0 / 255.0;
/// 最多考虑几层噪点叠加（0.749^6 ≈ 0.14，足够覆盖实际情况）。
const MAX_LAYERS: usize = 6;
/// 平均每通道误差超过这个值就认为没找到可信位置（真值处约 1~2）。
const MAX_MEAN_ERROR: f32 = 6.0;

fn data_uri_bytes(uri: &str) -> Option<Vec<u8>> {
    let (head, body) = uri.split_once(',')?;
    if !head.contains("base64") {
        return None;
    }
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.decode(body).ok()
}

/// 在背景图上滑动拼图块，返回缺口（拼图块左上角）的 (x, y)，原图像素。
fn locate_puzzle(bg_png: &[u8], piece_png: &[u8]) -> Option<(u32, u32)> {
    let bg = image::load_from_memory(bg_png).ok()?.to_rgb8();
    let piece = image::load_from_memory(piece_png).ok()?.to_rgba8();
    let (bg_w, bg_h) = bg.dimensions();
    let (p_w, p_h) = piece.dimensions();
    if p_w == 0 || p_h == 0 || p_w > bg_w || p_h > bg_h {
        return None;
    }

    // 采样：只取拼图块里不透明的像素（jigsaw 轮廓外是透明的，不能参与比对）
    let total = (p_w * p_h) as usize;
    let stride = (total / SAMPLE_LIMIT).max(1);
    let mut points: Vec<(u32, u32, [f32; 3])> = Vec::with_capacity(SAMPLE_LIMIT);
    let mut i = 0usize;
    while i < total {
        let (px, py) = (i as u32 % p_w, i as u32 / p_w);
        let p = piece.get_pixel(px, py);
        if p[3] > 200 {
            points.push((px, py, [p[0] as f32, p[1] as f32, p[2] as f32]));
        }
        i += stride;
    }
    if points.len() < 24 {
        return None; // 有效像素太少，定位不可信
    }

    // 0.749^k 与相邻两层的分界点 0.749^(k+0.5)
    let mut layer = [1.0f32; MAX_LAYERS + 2];
    let mut cut = [0.0f32; MAX_LAYERS + 1];
    for k in 1..=MAX_LAYERS {
        layer[k] = layer[k - 1] * GAP_DARKEN;
        cut[k - 1] = layer[k] * GAP_DARKEN.sqrt();
    }

    let mut best = (f32::MAX, 0u32, 0u32);
    for oy in 0..=(bg_h - p_h) {
        for ox in 0..=(bg_w - p_w) {
            let mut err = 0f32;
            for &(px, py, p) in points.iter() {
                let b = bg.get_pixel(ox + px, oy + py).0;
                let clear = (p[0] + p[1] + p[2]).max(1.0);
                let ratio = (b[0] as f32 + b[1] as f32 + b[2] as f32) / clear;
                // 按亮度比例反推这个点被压暗了几层（至少 1 层：缺口本身）
                let mut k = 1;
                while k < MAX_LAYERS && ratio < cut[k - 1] {
                    k += 1;
                }
                let f = layer[k];
                err += (b[0] as f32 - p[0] * f).abs()
                    + (b[1] as f32 - p[1] * f).abs()
                    + (b[2] as f32 - p[2] * f).abs();
                if err >= best.0 {
                    break; // 已经比当前最优差，没必要算完
                }
            }
            if err < best.0 {
                best = (err, ox, oy);
            }
        }
    }

    let mean_error = best.0 / (points.len() as f32 * 3.0);
    if mean_error > MAX_MEAN_ERROR {
        return None; // 背景过于均匀或图案对不上，宁可让前端退回左上角
    }
    Some((best.1, best.2))
}

/// 取挑战里缺口的纵坐标（原图像素）。
fn puzzle_gap_y(result: &CaptchaResult) -> Option<u32> {
    let piece_uri = result.extra.get("puzzle")?.as_str()?;
    let bg_png = data_uri_bytes(&result.image)?;
    let piece_png = data_uri_bytes(piece_uri)?;
    locate_puzzle(&bg_png, &piece_png).map(|(_, y)| y)
}
