use crate::control_api::remove_control_info;
use crate::process_manager::AppState;
use std::sync::Arc;
use tauri::image::Image;
use tauri::menu::{Menu, MenuBuilder, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Rect, WindowEvent, Wry,
};

pub const TRAY_ID: &str = "loyado-tray";
pub const TRAY_POPOVER_LABEL: &str = "tray-popover";
const POPOVER_WIDTH: f64 = 252.0;

pub fn show_main_window(app: &AppHandle) {
    hide_tray_popover(app);
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

pub fn hide_tray_popover(app: &AppHandle) {
    if let Some(pop) = app.get_webview_window(TRAY_POPOVER_LABEL) {
        let _ = pop.hide();
    }
}

/// Compact native menu shown only on right-click of the tray icon.
fn build_context_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let show_item = MenuItem::with_id(app, "tray:show", "打开 Loyado 主窗口", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "tray:quit", "退出 Loyado", true, None::<&str>)?;
    MenuBuilder::new(app)
        .item(&show_item)
        .item(&quit_item)
        .build()
}

/// Kept for compatibility with process_manager hooks; notifies the popover to refresh if open.
pub async fn refresh_tray_menu(app: &AppHandle, _state: &AppState) {
    let _ = app.emit("tray-refresh", ());
}

async fn compute_popover_height(state: &AppState) -> f64 {
    let count = state.apps.read().await.len();
    let header_h = 34.0;
    let footer_h = 34.0;
    let list_padding = 8.0;
    let row_h = 31.0;
    let visible_rows = if count == 0 {
        1.5
    } else {
        (count.min(8)) as f64
    };
    (header_h + footer_h + list_padding + visible_rows * row_h).clamp(118.0, 326.0)
}

fn position_and_show_popover(app: &AppHandle, rect: Rect, height: f64) {
    let Some(pop) = app.get_webview_window(TRAY_POPOVER_LABEL) else {
        return;
    };

    if pop.is_visible().unwrap_or(false) {
        let _ = pop.hide();
        return;
    }

    let scale = pop.scale_factor().unwrap_or(2.0);
    let icon_pos = rect.position.to_logical::<f64>(scale);
    let icon_size = rect.size.to_logical::<f64>(scale);

    let mut x = icon_pos.x + (icon_size.width / 2.0) - (POPOVER_WIDTH / 2.0);
    let y = icon_pos.y + icon_size.height + 6.0;

    if let Ok(Some(monitor)) = pop.current_monitor() {
        let m_pos = monitor.position().to_logical::<f64>(scale);
        let m_size = monitor.size().to_logical::<f64>(scale);
        let min_x = m_pos.x + 8.0;
        let max_x = m_pos.x + m_size.width - POPOVER_WIDTH - 8.0;
        x = x.clamp(min_x, max_x.max(min_x));
    }

    let _ = pop.set_size(LogicalSize::new(POPOVER_WIDTH, height));
    let _ = pop.set_position(LogicalPosition::new(x, y));
    let _ = pop.show();
    let _ = pop.set_focus();
    let _ = app.emit("tray-refresh", ());
}

pub fn setup_tray(app: &AppHandle, state: Arc<AppState>) -> tauri::Result<()> {
    let icon = Image::from_bytes(include_bytes!("../icons/tray-icon.png"))?;
    let context_menu = build_context_menu(app)?;

    // Auto-hide tray popover whenever it loses focus
    if let Some(pop) = app.get_webview_window(TRAY_POPOVER_LABEL) {
        let pop_clone = pop.clone();
        pop.on_window_event(move |event| {
            if let WindowEvent::Focused(false) = event {
                let _ = pop_clone.hide();
            }
        });
    }

    let state_for_menu = Arc::clone(&state);
    let state_for_click = Arc::clone(&state);

    TrayIconBuilder::with_id(TRAY_ID)
        .icon_templated(icon)
        .tooltip("Loyado · 本地 Web 应用管理器")
        .menu(&context_menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app_handle, event| {
            let id = event.id().as_ref();
            if id == "tray:show" {
                show_main_window(app_handle);
            } else if id == "tray:quit" {
                remove_control_info();
                state_for_menu.stop_all_blocking();
                app_handle.exit(0);
            }
        })
        .on_tray_icon_event(move |tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } = event
            {
                let handle = tray.app_handle().clone();
                let st = Arc::clone(&state_for_click);
                tauri::async_runtime::spawn(async move {
                    let h = compute_popover_height(&st).await;
                    let _ = handle.run_on_main_thread({
                        let h_clone = handle.clone();
                        move || {
                            position_and_show_popover(&h_clone, rect, h);
                        }
                    });
                });
            }
        })
        .build(app)?;

    Ok(())
}
