// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use tauri::{Monitor, PhysicalPosition, PhysicalSize, Position, Size, WebviewWindow};

use crate::window_preference::WindowSizePreference;

pub struct WindowPositioner;

impl WindowPositioner {
    const VERTICAL_OFFSET_FRACTION: f64 = 0.10;

    fn target_size_for_monitor(monitor: &Monitor, preferred: WindowSizePreference) -> (u32, u32) {
        let monitor_size = monitor.size();
        let width = preferred.width.min(monitor_size.width);
        let height = preferred.height.min(monitor_size.height);
        (width, height)
    }

    fn center_with_vertical_offset(window: &WebviewWindow, monitor: &Monitor) {
        let Ok(window_size) = window.outer_size() else {
            return;
        };
        let monitor_size = monitor.size();
        let monitor_position = monitor.position();

        let centered_x = (monitor_size.width as i32 - window_size.width as i32) / 2;
        let centered_y = (monitor_size.height as i32 - window_size.height as i32) / 2;
        let vertical_offset = (monitor_size.height as f64 * Self::VERTICAL_OFFSET_FRACTION) as i32;

        let x = monitor_position.x + centered_x;
        let max_y = monitor_position.y + monitor_size.height as i32 - window_size.height as i32;
        let y = (monitor_position.y + centered_y + vertical_offset).min(max_y);

        let _ = window.set_position(Position::Physical(PhysicalPosition { x, y }));
    }

    pub fn fit_to_primary_monitor(window: &WebviewWindow, preferred: WindowSizePreference) {
        let Ok(Some(monitor)) = window.primary_monitor() else {
            return;
        };
        Self::fit_to_monitor(window, &monitor, preferred);
    }

    pub fn fit_to_monitor(window: &WebviewWindow, monitor: &Monitor, preferred: WindowSizePreference) {
        let (width, height) = Self::target_size_for_monitor(monitor, preferred);
        let _ = window.set_size(Size::Physical(PhysicalSize { width, height }));
        Self::center_with_vertical_offset(window, monitor);
    }

    pub fn clamp_to_monitor(window: &WebviewWindow, monitor: &Monitor) {
        let (Ok(window_size), Ok(window_position)) = (window.outer_size(), window.outer_position()) else {
            return;
        };
        let monitor_size = monitor.size();
        let monitor_position = monitor.position();

        let min_x = monitor_position.x;
        let max_x = monitor_position.x + monitor_size.width as i32 - window_size.width as i32;
        let min_y = monitor_position.y;
        let max_y = monitor_position.y + monitor_size.height as i32 - window_size.height as i32;

        let clamped_x = window_position.x.clamp(min_x.min(max_x), max_x.max(min_x));
        let clamped_y = window_position.y.clamp(min_y.min(max_y), max_y.max(min_y));

        if clamped_x != window_position.x || clamped_y != window_position.y {
            let _ = window.set_position(Position::Physical(PhysicalPosition { x: clamped_x, y: clamped_y }));
        }
    }

    pub fn monitor_containing_window(window: &WebviewWindow) -> Option<Monitor> {
        let window_position = window.outer_position().ok()?;
        let window_size = window.outer_size().ok()?;
        let center_x = window_position.x + window_size.width as i32 / 2;
        let center_y = window_position.y + window_size.height as i32 / 2;

        let monitors = window.available_monitors().ok()?;
        monitors.into_iter().find(|monitor| {
            let position = monitor.position();
            let size = monitor.size();
            center_x >= position.x
                && center_x < position.x + size.width as i32
                && center_y >= position.y
                && center_y < position.y + size.height as i32
        })
    }

    pub fn next_monitor(window: &WebviewWindow, current: &Monitor) -> Option<Monitor> {
        let mut monitors = window.available_monitors().ok()?;
        if monitors.is_empty() {
            return None;
        }
        monitors.sort_by_key(|monitor| monitor.position().x);
        let current_index = monitors.iter().position(|monitor| monitor.position() == current.position())?;
        let next_index = (current_index + 1) % monitors.len();
        Some(monitors.remove(next_index))
    }
}
