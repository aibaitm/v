use super::components::tab::TabView;
use eframe::egui;

/// 显示中心内容区域（页面切换）
pub fn content(ui: &mut egui::Ui, selected: &str, image_tab: &mut usize, database_tab: &mut usize) {
    egui::CentralPanel::default().show_inside(ui, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| match selected {
            "home" => {
                ui.label("欢迎使用 V 应用！");
            }
            "images" => {
                let tabs = ["浏览", "上传", "管理"];
                TabView::new(&tabs, image_tab).show(ui, |ui, current| {
                    match current {
                        0 => ui.label("图片浏览区域 - 建设中..."),
                        1 => ui.label("图片上传区域 - 建设中..."),
                        2 => ui.label("图片管理区域 - 建设中..."),
                        _ => unreachable!(),
                    };
                });
            }
            "database" => {
                let tabs = ["表结构", "查询", "导入导出"];
                TabView::new(&tabs, database_tab).show(ui, |ui, current| {
                    match current {
                        0 => ui.label("表结构视图 - 建设中..."),
                        1 => ui.label("查询编辑器 - 建设中..."),
                        2 => ui.label("导入导出工具 - 建设中..."),
                        _ => unreachable!(),
                    };
                });
            }
            "user_settings" => {
                ui.label("用户设置页面 - 建设中...");
            }
            "system_settings" | "display" | "resolution" | "advanced"
            | "hdr" | "refresh_rate" | "scale" | "theme" | "network" => {
                ui.label(format!("{} 页面 - 建设中...", selected));
            }
            _ => {
                ui.label(format!("未找到页面: {}", selected));
            }
        });
    });
}
