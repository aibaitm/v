use eframe::egui::{self, vec2};
use std::sync::Arc;

// 应用设置
pub const APP_NAME: &str = "V";
// pub const APP_VERSION: &str = "0.1.0";

// 窗口配置
pub const WINDOWS_HEIGHT: f32 = 500.0;
pub const WINDOWS_WIDTH: f32 = 800.0;

// 字体配置
pub const FONT_PATHS: &'static [&'static str] = &[
    ".\\assets\\fonts\\m.otf", // 明日方舟体
    // ".\\assets\\fonts\\h.ttf", // 手写体
    // ".\\assets\\fonts\\z.ttf", // 江湖体
    // ".\\assets\\fonts\\a.ttf",  // 阿里妈妈体
    // ".\\assets\\fonts\\bl.ttf", // 阿里妈妈体
    ".\\assets\\fonts\\s.otf", // 思源黑体
];
// pub const DEFAULT_FONT_SIZE: f32 = 16.0;

/// 应用设置管理器，负责加载字体和图标等基础应用配置
pub struct Config;
impl Config {
    pub fn set_windows_size() -> Option<egui::ViewportBuilder> {
        // 配置全局窗口大小
        Some(egui::ViewportBuilder::default().with_inner_size(vec2(WINDOWS_WIDTH, WINDOWS_HEIGHT)))
    }

    /// 加载应用图标
    pub fn load_icon() -> Option<Arc<egui::viewport::IconData>> {
        if let Ok(image) = image::open("assets//icons//h.png") {
            let rgba = image.to_rgba8();
            let (width, height) = rgba.dimensions();
            let icon_data = egui::viewport::IconData {
                rgba: rgba.into_raw(),
                width,
                height,
            };
            log::info!("应用图标已加载: {}x{}", width, height);
            Some(Arc::new(icon_data))
        } else {
            log::warn!("警告: 无法加载应用图标 assets/icons/h.png");
            None
        }
    }

    /// 配置应用字体
    pub fn setup_fonts(cc: &eframe::CreationContext<'_>) {
        // 加载默认字体
        let mut fonts = egui::FontDefinitions::default();

        // 添加中文字体文件
        for font_path in FONT_PATHS {
            if std::path::Path::new(font_path).exists() {
                // 尝试加载字体文件
                if let Ok(font_data) = std::fs::read(font_path) {
                    let font_name = format!(
                        "custom_{}",
                        std::path::Path::new(font_path)
                            .file_name()
                            .unwrap()
                            .to_string_lossy()
                    );
                    fonts.font_data.insert(
                        font_name.clone(),
                        egui::FontData::from_owned(font_data).into(),
                    );

                    // 将中文字体添加到字体族中
                    // 首先添加到比例字体族（用于大多数文本）
                    fonts
                        .families
                        .entry(egui::FontFamily::Proportional)
                        .or_insert_with(Vec::new)
                        .insert(0, font_name.clone());

                    // 同时添加到等宽字体族
                    fonts
                        .families
                        .entry(egui::FontFamily::Monospace)
                        .or_insert_with(Vec::new)
                        .insert(0, font_name.clone());
                }
            }
        }

        // 设置字体
        cc.egui_ctx.set_fonts(fonts);
    }
}
