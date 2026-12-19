use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, Runtime, WebviewWindow, WindowEvent,
};

const MIN_WINDOW_WIDTH: u32 = 640;
const MIN_WINDOW_HEIGHT: u32 = 480;
const WINDOW_STATE_FILE_NAME: &str = "window-state.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WindowState {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

fn window_state_path<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    let app_data_dir = app.path().app_data_dir().ok()?;
    std::fs::create_dir_all(&app_data_dir).ok()?;
    Some(app_data_dir.join(WINDOW_STATE_FILE_NAME))
}

/// 启动时恢复上次关闭窗口时保存的位置和大小；状态文件损坏或窗口不在任何显示器内时保持默认布局
pub fn restore<R: Runtime>(window: &WebviewWindow<R>) {
    let Some(state_path) = window_state_path(window.app_handle()) else {
        return;
    };
    let Ok(state_json) = std::fs::read_to_string(state_path) else {
        return;
    };
    let Ok(state) = serde_json::from_str::<WindowState>(&state_json) else {
        return;
    };

    let width = state.width.max(MIN_WINDOW_WIDTH);
    let height = state.height.max(MIN_WINDOW_HEIGHT);
    let _ = window.set_size(PhysicalSize::new(width, height));
    if intersects_any_monitor(window, state.x, state.y, width, height) {
        let _ = window.set_position(PhysicalPosition::new(state.x, state.y));
    }
}

/// 只在关闭窗口时保存，避免拖动/缩放过程中频繁写文件和记录中间位置
pub fn track<R: Runtime>(window: &WebviewWindow<R>) {
    let tracked_window = window.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::CloseRequested { .. }) {
            save(&tracked_window);
        }
    });
}

fn save<R: Runtime>(window: &WebviewWindow<R>) {
    // 最大化/最小化时读到的是系统窗口边界，不代表用户拖动后的普通窗口大小
    let is_maximized = window.is_maximized().unwrap_or(false);
    let is_minimized = window.is_minimized().unwrap_or(false);
    if is_maximized || is_minimized {
        return;
    }

    let (Ok(position), Ok(size)) = (window.outer_position(), window.outer_size()) else {
        return;
    };
    let Some(state_path) = window_state_path(window.app_handle()) else {
        return;
    };
    let state = WindowState {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    };
    let Ok(state_json) = serde_json::to_string_pretty(&state) else {
        return;
    };
    let _ = std::fs::write(state_path, state_json);
}

fn intersects_any_monitor<R: Runtime>(
    window: &WebviewWindow<R>,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) -> bool {
    let Ok(monitors) = window.available_monitors() else {
        return false;
    };

    monitors.iter().any(|monitor| {
        let monitor_position = monitor.position();
        let monitor_size = monitor.size();
        let monitor_left = i64::from(monitor_position.x);
        let monitor_top = i64::from(monitor_position.y);
        let monitor_right = monitor_left + i64::from(monitor_size.width);
        let monitor_bottom = monitor_top + i64::from(monitor_size.height);
        let window_left = i64::from(x);
        let window_top = i64::from(y);
        let window_right = window_left + i64::from(width);
        let window_bottom = window_top + i64::from(height);

        let visible_width = window_right.min(monitor_right) - window_left.max(monitor_left);
        let visible_height = window_bottom.min(monitor_bottom) - window_top.max(monitor_top);
        visible_width > 0 && visible_height > 0
    })
}
