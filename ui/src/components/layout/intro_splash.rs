// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use std::time::Duration;

use leptos::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, HtmlMediaElement};

fn centered_square_clip_path() -> String {
    let Some(window) = web_sys::window() else {
        return String::from("inset(0px round 0px)");
    };
    let (Ok(width), Ok(height)) = (window.inner_width(), window.inner_height()) else {
        return String::from("inset(0px round 0px)");
    };
    let (Some(viewport_width), Some(viewport_height)) = (width.as_f64(), height.as_f64()) else {
        return String::from("inset(0px round 0px)");
    };
    let square_size = viewport_width.min(viewport_height);
    let horizontal_margin = ((viewport_width - square_size) / 2.0).max(0.0);
    let vertical_margin = ((viewport_height - square_size) / 2.0).max(0.0);
    format!("inset({vertical_margin}px {horizontal_margin}px {vertical_margin}px {horizontal_margin}px round 0px)")
}

#[component]
pub fn IntroSplash(#[prop(into)] on_done: Callback<()>) -> impl IntoView {
    let fallback = create_rw_signal(false);
    let finished = create_rw_signal(false);
    let clip_path = create_rw_signal(centered_square_clip_path());

    let dock_clip_path = move || -> Option<String> {
        let window = web_sys::window()?;
        let document = window.document()?;
        let dock = document.query_selector(".glass-dock").ok()??;
        let dock: HtmlElement = dock.dyn_into().ok()?;
        let rect = dock.get_bounding_client_rect();
        let viewport_width = window.inner_width().ok()?.as_f64()?;
        let viewport_height = window.inner_height().ok()?.as_f64()?;
        let top = rect.top();
        let left = rect.left();
        let right = viewport_width - rect.right();
        let bottom = viewport_height - rect.bottom();
        Some(format!("inset({top}px {right}px {bottom}px {left}px round 28px)"))
    };

    let finish = move || {
        if finished.get_untracked() {
            return;
        }
        finished.set(true);
        clip_path.set(dock_clip_path().unwrap_or_else(|| String::from("inset(100% round 28px)")));
        set_timeout(move || on_done.call(()), Duration::from_millis(650));
    };

    let on_video_error = move |_| {
        fallback.set(true);
        set_timeout(finish, Duration::from_millis(2400));
    };

    let on_video_play = move |ev: ev::Event| {
        const INTRO_VOLUME: f64 = 0.2;
        if let Some(media) = ev.target().and_then(|target| target.dyn_into::<HtmlMediaElement>().ok()) {
            media.set_volume(INTRO_VOLUME);
            media.set_muted(false);
        }
    };

    let keydown_handle = window_event_listener(ev::keydown, move |_| finish());
    on_cleanup(move || keydown_handle.remove());

    let overlay_style =
        move || format!("clip-path: {}; transition: clip-path 650ms cubic-bezier(0.2, 0.8, 0.2, 1);", clip_path.get());

    view! {
        <div class="fixed inset-0 z-[100] overflow-hidden" style=overlay_style on:click=move |_| finish()>
            <div class="absolute left-1/2 top-1/2 aspect-square h-screen -translate-x-1/2 -translate-y-1/2 overflow-hidden bg-black">
                <Show
                    when=move || !fallback.get()
                    fallback=|| view! {
                        <div class="intro-logo flex h-full w-full flex-col items-center justify-center gap-4">
                            <img src="media/logo-white.png" alt="gutla" class="h-16 w-16 object-contain" />
                            <div class="text-2xl font-bold tracking-tight">"gutla"</div>
                            <div class="text-xs text-ink-faint">"Trading bot"</div>
                        </div>
                    }
                >
                    <video
                        class="h-full w-full object-cover"
                        src="media/intro.mp4"
                        autoplay=true
                        muted=true
                        playsinline=true
                        on:ended=move |_| finish()
                        on:error=on_video_error
                        on:play=on_video_play
                    ></video>
                </Show>
                <div class="absolute bottom-6 right-8 text-[11px] text-ink-faint">"click or press any key to skip"</div>
            </div>
        </div>
    }
}
