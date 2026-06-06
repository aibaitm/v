use eframe::egui;

/// 显示右侧设置栏
pub fn side(ui: &mut egui::Ui) {
    egui::Panel::right("right").show_inside(ui, |ui| {
        ui.vertical(|ui| {
            ui.label("🟢 就绪");
            ui.separator();
            ui.label("📄 中文测试应用");
            ui.separator();
            ui.label("🖥️ Windows 11");
            ui.separator();
            ui.label("🔤 字体：微软雅黑/宋体/黑体");
            ui.separator();
            ui.label("🕐 就绪时间：待更新");
        });
    });
}
