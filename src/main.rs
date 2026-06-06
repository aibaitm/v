// 隐藏控制台窗口（仅在发布release版本中）
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;

fn main() {
    app::APP::run();
}
