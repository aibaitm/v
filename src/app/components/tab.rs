//! 可复用的 UI 组件模块

use eframe::egui;

/// 标签页视图组件，管理多个标签页
///
/// # 示例
/// ```
/// use crate::app::components::TabView;
///
/// let tabs = ["标签1", "标签2", "标签3"];
/// let mut current_tab = 0;
///
/// TabView::new(&tabs, &mut current_tab).show(ui, |ui, current| {
///     match current {
///         0 => ui.label("标签1的内容"),
///         1 => ui.label("标签2的内容"),
///         2 => ui.label("标签3的内容"),
///         _ => unreachable!(),
///     }
/// });
/// ```
pub struct TabView<'a> {
    tabs: Vec<&'a str>,
    current: &'a mut usize,
}

impl<'a> TabView<'a> {
    /// 创建新的标签页视图
    ///
    /// # 参数
    /// - `tabs`: 标签名称切片
    /// - `current`: 当前选中的标签索引的可变引用
    pub fn new(tabs: &[&'a str], current: &'a mut usize) -> Self {
        Self {
            tabs: tabs.to_vec(),
            current,
        }
    }

    /// 显示标签页视图
    ///
    /// # 参数
    /// - `ui`: egui的UI上下文
    /// - `content`: 闭包，接收UI上下文和当前标签索引，用于渲染标签页内容
    pub fn show(&mut self, ui: &mut egui::Ui, mut content: impl FnMut(&mut egui::Ui, usize)) {
        // 显示标签栏
        ui.horizontal(|ui| {
            for (idx, tab_name) in self.tabs.iter().enumerate() {
                let selected = *self.current == idx;
                if ui.selectable_label(selected, *tab_name).clicked() {
                    *self.current = idx;
                }
                ui.separator();
            }

            // 添加弹性空间使标签靠左
            ui.add_space(ui.available_width());
        });

        ui.separator();

        // 显示当前选中的标签页内容
        content(ui, *self.current);
    }
}
