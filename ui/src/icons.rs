// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

fn icon_path(kind: &str) -> &'static str {
    match kind {
        "home" => r#"<path d="M3 11l9-8 9 8"/><path d="M5 10v10h14V10"/>"#,
        "dashboard" => r#"<rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="14" y="14" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/>"#,
        "line-chart" => r#"<path d="M3 3v18h18"/><path d="M7 15l4-5 4 3 5-7"/>"#,
        "wallet" => r#"<rect x="2" y="6" width="20" height="14" rx="2"/><path d="M2 10h20"/><circle cx="17" cy="15" r="1.2"/>"#,
        "newspaper" => r#"<rect x="3" y="5" width="14" height="14" rx="1"/><path d="M7 9h6M7 12h6M7 15h4"/><path d="M17 8h4v10a2 2 0 0 1-2 2h-2"/>"#,
        "radar" => r#"<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="1.2"/><path d="M12 12l6-4"/>"#,
        "share" => r#"<circle cx="6" cy="12" r="2.5"/><circle cx="18" cy="6" r="2.5"/><circle cx="18" cy="18" r="2.5"/><path d="M8.2 10.8l7.6-4.4M8.2 13.2l7.6 4.4"/>"#,
        "activity" => r#"<path d="M3 12h4l3 8 4-16 3 8h4"/>"#,
        "settings" => r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1a2 2 0 1 1-2.9 2.9l-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1-1.6 1.7 1.7 0 0 0-1.9.3l-.1.1a2 2 0 1 1-2.9-2.9l.1-.1a1.7 1.7 0 0 0 .3-1.9 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.6-1 1.7 1.7 0 0 0-.3-1.9l-.1-.1a2 2 0 1 1 2.9-2.9l.1.1a1.7 1.7 0 0 0 1.9.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.9-.3l.1-.1a2 2 0 1 1 2.9 2.9l-.1.1a1.7 1.7 0 0 0-.3 1.9V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>"#,
        "search" => r#"<circle cx="11" cy="11" r="7"/><path d="M21 21l-4.3-4.3"/>"#,
        "star" => r#"<path d="M12 2l3.1 6.3 6.9 1-5 4.9 1.2 6.8L12 17.8 5.8 21l1.2-6.8-5-4.9 6.9-1z"/>"#,
        "star-filled" => r#"<path fill="currentColor" d="M12 2l3.1 6.3 6.9 1-5 4.9 1.2 6.8L12 17.8 5.8 21l1.2-6.8-5-4.9 6.9-1z"/>"#,
        "cursor" => r#"<path d="M4 3l7 17 2.2-6.8L20 11z"/>"#,
        "trend-up" => r#"<path d="M3 17l6-6 4 4 8-8"/><path d="M15 6h6v6"/>"#,
        "minus" => r#"<path d="M4 12h16"/>"#,
        "pencil" => r#"<path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z"/>"#,
        "triangle" => r#"<path d="M12 3l9 18H3z"/>"#,
        "eraser" => r#"<path d="M16 3l5 5-9.5 9.5H7L2.5 13z"/><path d="M9 21h10"/>"#,
        "check" => r#"<path d="M20 6L9 17l-5-5"/>"#,
        _ => "",
    }
}

#[component]
pub fn Icon(
    #[prop(into)] kind: String,
    #[prop(default = 16)] size: u32,
    #[prop(default = "".to_string(), into)] class: String,
) -> impl IntoView {
    let path = icon_path(&kind);
    view! {
        <svg
            width=size
            height=size
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class=class
            inner_html=path
        ></svg>
    }
}
