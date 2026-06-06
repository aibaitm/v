//! 可复用的树状组件

use eframe::egui;

/// 树节点定义
///
/// # 示例
/// ```
/// TreeView::new(vec![
///     TreeNode::leaf("首页", "home"),
///     TreeNode::folder("数据管理", "data", vec![
///         TreeNode::leaf("图片库", "images"),
///         TreeNode::leaf("数据库", "database"),
///     ]),
///     TreeNode::folder("设置", "settings", vec![
///         TreeNode::leaf("用户设置", "user_settings"),
///         TreeNode::leaf("系统设置", "system_settings"),
///     ]),
/// ])
/// ```
#[derive(Clone, Debug)]
pub struct TreeNode {
    /// 显示名称
    pub label: String,
    /// 唯一标识，用于区分选中状态
    pub id: String,
    /// 子节点（为空表示叶子节点）
    pub children: Vec<TreeNode>,
    /// 是否展开子节点
    pub expanded: bool,
}

impl TreeNode {
    /// 创建叶子节点（无子节点）
    pub fn leaf(label: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            id: id.into(),
            children: Vec::new(),
            expanded: false,
        }
    }

    /// 创建可展开的文件夹节点
    pub fn folder(
        label: impl Into<String>,
        id: impl Into<String>,
        children: Vec<TreeNode>,
    ) -> Self {
        Self {
            label: label.into(),
            id: id.into(),
            children,
            expanded: false,
        }
    }
}

/// 树状视图组件，用于侧边栏等场景的分级导航
///
/// # 示例
/// ```
/// use crate::app::components::{TreeView, TreeNode};
///
/// let mut selected = String::from("home");
///
/// let tree = vec![
///     TreeNode::leaf("首页", "home"),
///     TreeNode::folder("数据", "data", vec![
///         TreeNode::leaf("图片库", "images"),
///         TreeNode::leaf("数据库", "database"),
///     ]),
/// ];
///
/// TreeView::new(&tree, &mut selected).show(ui);
/// ```
pub struct TreeView<'a> {
    nodes: &'a mut Vec<TreeNode>,
    selected: &'a mut String,
}

impl<'a> TreeView<'a> {
    /// 创建新的树状视图
    ///
    /// # 参数
    /// - `nodes`: 树节点的可变引用（会修改展开/折叠状态）
    /// - `selected`: 当前选中节点 id 的可变引用
    pub fn new(nodes: &'a mut Vec<TreeNode>, selected: &'a mut String) -> Self {
        Self { nodes, selected }
    }

    /// 显示树状视图
    ///
    /// # 参数
    /// - `ui`: egui 的 UI 上下文
    pub fn show(&mut self, ui: &mut egui::Ui) {
        // 需要用临时变量避免借用冲突
        let selected = &mut *self.selected;
        let nodes_ptr = self.nodes as *mut Vec<TreeNode>;
        // SAFETY: 递归过程中不会同时可变借用同一节点
        let nodes = unsafe { &mut *nodes_ptr };
        render_nodes(ui, nodes, selected);
    }
}

fn render_nodes(ui: &mut egui::Ui, nodes: &mut Vec<TreeNode>, selected: &mut String) {
    render_tree(ui, nodes, selected, 0, &mut vec![]);
}

fn render_tree(
    ui: &mut egui::Ui,
    nodes: &mut Vec<TreeNode>,
    selected: &mut String,
    depth: usize,
    counters: &mut Vec<usize>,
) {
    counters.push(0);
    for node in nodes.iter_mut() {
        let last = counters.len() - 1;
        counters[last] += 1;

        // 层数 + 末位序号，如 "[2]3."
        let depth_mark = if depth > 0 {
            format!("[{}]", depth)
        } else {
            String::new()
        };
        let num = counters[last];

        let label = format!("{depth_mark}{num}. {node}", node = node.label);
        // 用 node.id 作为稳定 id，避免编号变化导致 widget id 漂移
        ui.push_id(node.id.clone(), |ui| {
            let response = ui.selectable_label(*selected == node.id, label);
            if node.children.is_empty() {
                // 叶子节点
                if response.clicked() {
                    *selected = node.id.clone();
                }
            } else {
                // 文件夹节点
                if response.clicked() {
                    node.expanded = !node.expanded;
                }

                if node.expanded {
                    render_tree(ui, &mut node.children, selected, depth + 1, counters);
                }
            }
        });
    }
    counters.pop();
}
