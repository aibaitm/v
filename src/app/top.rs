use eframe::egui;

/// 显示顶部菜单栏
pub fn menu(ui: &mut egui::Ui) {
    egui::Panel::top("menu").show_inside(ui, |ui| {
        ui.horizontal(|ui| {
            // 文件菜单
            ui.menu_button("文件", |ui| {
                if ui.button("打开...").clicked() {
                    log::info!("打开文件");
                }
                if ui.button("新建").clicked() {
                    log::info!("新建文件");
                }
                if ui.button("保存").clicked() {
                    log::info!("保存文件");
                }
                if ui.button("另存为...").clicked() {
                    log::info!("另存为");
                }
                ui.separator();
                if ui.button("打印...").clicked() {
                    log::info!("打印");
                }
                ui.separator();
                if ui.button("退出").clicked() {
                    std::process::exit(0);
                }
            });

            // 编辑菜单
            ui.menu_button("编辑", |ui| {
                if ui.button("撤销").clicked() {
                    log::info!("撤销");
                }
                if ui.button("重做").clicked() {
                    log::info!("重做");
                }
                ui.separator();
                if ui.button("剪切").clicked() {
                    log::info!("剪切");
                }
                if ui.button("复制").clicked() {
                    log::info!("复制");
                }
                if ui.button("粘贴").clicked() {
                    log::info!("粘贴");
                }
                if ui.button("删除").clicked() {
                    log::info!("删除");
                }
                ui.separator();
                if ui.button("查找...").clicked() {
                    log::info!("查找");
                }
                if ui.button("替换...").clicked() {
                    log::info!("替换");
                }
            });

            // 导航菜单
            ui.menu_button("导航", |ui| {
                if ui.button("主页").clicked() {
                    log::info!("导航到主页");
                }
                if ui.button("后退").clicked() {
                    log::info!("后退");
                }
                if ui.button("前进").clicked() {
                    log::info!("前进");
                }
                ui.separator();
                if ui.button("书签").clicked() {
                    log::info!("书签");
                }
                if ui.button("历史记录").clicked() {
                    log::info!("历史记录");
                }
            });

            // 搜索菜单
            ui.menu_button("搜索", |ui| {
                if ui.button("查找").clicked() {
                    log::info!("查找");
                }
                if ui.button("查找下一个").clicked() {
                    log::info!("查找下一个");
                }
                if ui.button("查找上一个").clicked() {
                    log::info!("查找上一个");
                }
                ui.separator();
                if ui.button("在网页中搜索...").clicked() {
                    log::info!("在网页中搜索");
                }
            });

            // 数据库菜单
            ui.menu_button("数据库", |ui| {
                if ui.button("新建数据库").clicked() {
                    log::info!("新建数据库");
                }
                if ui.button("打开数据库...").clicked() {
                    log::info!("打开数据库");
                }
                if ui.button("保存数据库").clicked() {
                    log::info!("保存数据库");
                }
                ui.separator();
                if ui.button("刷新连接").clicked() {
                    log::info!("刷新连接");
                }
                if ui.button("连接管理").clicked() {
                    log::info!("连接管理");
                }
            });

            // 窗口菜单
            ui.menu_button("窗口", |ui| {
                if ui.button("刷新窗口").clicked() {
                    log::info!("刷新窗口");
                }
                if ui.button("排列窗口").clicked() {
                    log::info!("排列窗口");
                }
                if ui.button("平铺窗口").clicked() {
                    log::info!("平铺窗口");
                }
                if ui.button("层叠窗口").clicked() {
                    log::info!("层叠窗口");
                }
                ui.separator();
                if ui.button("显示/隐藏工具栏").clicked() {
                    log::info!("显示/隐藏工具栏");
                }
                if ui.button("显示/隐藏状态栏").clicked() {
                    log::info!("显示/隐藏状态栏");
                }
            });

            // 帮助菜单
            ui.menu_button("帮助", |ui| {
                if ui.button("用户手册").clicked() {
                    log::info!("打开用户手册");
                }
                if ui.button("教程视频").clicked() {
                    log::info!("打开教程视频");
                }
                if ui.button("在线帮助").clicked() {
                    log::info!("打开在线帮助");
                }
                ui.separator();
                if ui.button("关于").clicked() {
                    log::info!("显示关于信息");
                }
                if ui.button("检查更新").clicked() {
                    log::info!("检查更新");
                }
            });
        });
    });
}
