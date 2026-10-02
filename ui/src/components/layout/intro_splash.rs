// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use std::time::Duration;

use leptos::*;

#[component]
pub fn IntroSplash(#[prop(into)] on_done: Callback<()>) -> impl IntoView {
    let fallback = create_rw_signal(false);
    let leaving = create_rw_signal(false);

    let finish = move || {
        if leaving.get_untracked() {
            return;
        }
        leaving.set(true);
        set_timeout(move || on_done.call(()), Duration::from_millis(450));
    };

    let on_video_error = move |_| {
        fallback.set(true);
        set_timeout(finish, Duration::from_millis(2400));
    };

    window_event_listener(ev::keydown, move |_| finish());

    let root_class = move || {
        if leaving.get() {
            "fixed inset-0 z-[100] flex items-center justify-center bg-black opacity-0 transition-opacity duration-500"
        } else {
            "fixed inset-0 z-[100] flex items-center justify-center bg-black transition-opacity duration-500"
        }
    };

    view! {
        <div class=root_class on:click=move |_| finish()>
            <Show
                when=move || !fallback.get()
                fallback=|| view! {
                    <div class="intro-logo glass-card flex flex-col items-center gap-4 rounded-[32px] px-14 py-10">
                        <div class="flex h-16 w-16 items-center justify-center rounded-2xl bg-accent">
                            <span class="text-3xl font-extrabold text-accent-ink">"g"</span>
                        </div>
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
                ></video>
            </Show>
            <div class="absolute bottom-6 right-8 text-[11px] text-ink-faint">"click or press any key to skip"</div>
        </div>
    }
}
