// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use tauri::WebviewWindow;

#[derive(Clone, Copy, Deserialize)]
pub struct CaptureRect {
    pub top: f64,
    pub left: f64,
    pub width: f64,
    pub height: f64,
}

pub struct CaptureRegionState {
    capture_all: bool,
    rect: Option<CaptureRect>,
}

impl Default for CaptureRegionState {
    fn default() -> Self {
        Self { capture_all: true, rect: None }
    }
}

pub struct WindowCapturePoller;

impl WindowCapturePoller {
    const POLL_INTERVAL: Duration = Duration::from_millis(30);

    pub fn set_region(state: &Mutex<CaptureRegionState>, capture_all: bool, rect: Option<CaptureRect>) {
        let mut guard = state.lock().unwrap();
        guard.capture_all = capture_all;
        guard.rect = rect;
    }

    fn cursor_inside_rect(window: &WebviewWindow, rect: &CaptureRect) -> bool {
        let (Ok(cursor), Ok(inner_position), Ok(scale_factor)) =
            (window.cursor_position(), window.inner_position(), window.scale_factor())
        else {
            return true;
        };
        let left = inner_position.x as f64 + rect.left * scale_factor;
        let top = inner_position.y as f64 + rect.top * scale_factor;
        let right = left + rect.width * scale_factor;
        let bottom = top + rect.height * scale_factor;
        cursor.x >= left && cursor.x <= right && cursor.y >= top && cursor.y <= bottom
    }

    pub fn start(window: WebviewWindow, state: Arc<Mutex<CaptureRegionState>>) {
        thread::spawn(move || {
            let mut last_ignore = false;
            loop {
                thread::sleep(Self::POLL_INTERVAL);
                let (capture_all, rect) = {
                    let guard = state.lock().unwrap();
                    (guard.capture_all, guard.rect)
                };
                let ignore = if capture_all {
                    false
                } else {
                    match rect {
                        Some(rect) => !Self::cursor_inside_rect(&window, &rect),
                        None => false,
                    }
                };
                if ignore != last_ignore {
                    eprintln!("gutla: capture poller set_ignore_cursor_events({ignore})");
                    let _ = window.set_ignore_cursor_events(ignore);
                    last_ignore = ignore;
                }
            }
        });
    }
}
