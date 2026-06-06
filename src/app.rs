mod bottom;
mod center;
mod components;
mod left;
// mod right;
mod top;

use crate::config;
use components::tree::TreeNode;
use eframe::egui;

pub struct APP {
    /// 左侧导航树节点
    tree_nodes: Vec<TreeNode>,
    /// 当前选中的节点 id
    selected: String,
    /// 图片库标签页
    image_tab: usize,
    /// 数据库标签页
    database_tab: usize,
}

impl Default for APP {
    fn default() -> Self {
        let tree_nodes = vec![
            TreeNode::leaf("首页", "home"),
            TreeNode::folder(
                "数据管理",
                "data",
                vec![
                    TreeNode::leaf("图片库", "images"),
                    TreeNode::leaf("数据库", "database"),
                ],
            ),
            TreeNode::folder(
                "设置",
                "settings",
                vec![
                    TreeNode::leaf("用户设置", "user_settings"),
                    TreeNode::folder(
                        "系统设置",
                        "system_settings",
                        vec![
                            TreeNode::folder(
                                "显示",
                                "display",
                                vec![
                                    TreeNode::folder(
                                        "分辨率",
                                        "resolution",
                                        vec![
                                            TreeNode::folder(
                                                "高级",
                                                "advanced",
                                                vec![
                                                    TreeNode::leaf("HDR", "hdr"),
                                                    TreeNode::leaf("刷新率", "refresh_rate"),
                                                ],
                                            ),
                                            TreeNode::leaf("缩放", "scale"),
                                        ],
                                    ),
                                    TreeNode::leaf("主题", "theme"),
                                ],
                            ),
                            TreeNode::leaf("网络", "network"),
                        ],
                    ),
                ],
            ),
        ];

        Self {
            tree_nodes,
            selected: String::from("home"),
            image_tab: 0,
            database_tab: 0,
        }
    }
}

impl eframe::App for APP {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // 显示顶部菜单栏
        top::menu(ui);

        // 显示底部状态栏
        bottom::status(ui);

        // 显示左侧导航栏（树状结构）
        left::side(ui, &mut self.tree_nodes, &mut self.selected);

        // 显示右侧设置面板 暂时用不到
        // right::side(ui);

        // 显示中央内容面板（页面切换，含标签页）
        center::content(
            ui,
            &self.selected,
            &mut self.image_tab,
            &mut self.database_tab,
        );
    }
}

impl APP {
    pub fn run() {
        env_logger::init();
        let mut options = eframe::NativeOptions::default();

        // 设置窗口大小
        if let Some(viewport) = config::Config::set_windows_size() {
            options.viewport = viewport;
        } else {
            log::warn!(
                "使用默认窗口大小: {}x{}",
                config::WINDOWS_WIDTH,
                config::WINDOWS_HEIGHT
            );
        }

        // 加载应用图标
        if let Some(icon) = config::Config::load_icon() {
            options.viewport.icon = Some(icon);
        } else {
            log::warn!("应用图标加载失败，使用默认图标");
        }
        eframe::run_native(
            config::APP_NAME,
            options,
            Box::new(|cc| {
                // 配置应用字体
                config::Config::setup_fonts(cc);

                Ok(Box::<APP>::default())
            }),
        )
        // 没救了，毁灭吧，直接退出
        .expect("eframe 运行失败");
    }
}
