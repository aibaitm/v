use super::components::tree::{TreeNode, TreeView};
use eframe::egui;

/// 显示左侧导航栏（树状结构）
pub fn side(ui: &mut egui::Ui, nodes: &mut Vec<TreeNode>, selected: &mut String) {
    egui::Panel::left("left")
        .resizable(true)
        .show_inside(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                TreeView::new(nodes, selected).show(ui);
            });
        });
}
