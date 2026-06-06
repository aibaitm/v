use eframe::egui;

/// 显示底部状态栏面板
pub fn status(ui: &mut egui::Ui) {
    egui::Panel::bottom("bottom").show_inside(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label("🟢 就绪");
        });
    });
}
