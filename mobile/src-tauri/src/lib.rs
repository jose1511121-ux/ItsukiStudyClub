// Itsuki Study Club — unofficial Android shell (Rust + Tauri v2 + Android WebView).
//
// Native wrapper around the official site: no content is copied or re-hosted,
// sign-in, plans, videos, chat and payments all stay on itsukistudyclub.com
// (Stripe). Built with AI assistance; experimental, not affiliated with the site.

use tauri::{WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

const APP_NAME: &str = "Itsuki Study Club";
const HOME_URL: &str = "https://itsukistudyclub.com/";

// Present as a regular mobile Chrome rather than an embedded WebView ("; wv"
// marker). Some sign-in / bot-protection checks reject embedded browsers.
const USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 14; Mobile) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Mobile Safari/537.36";

// ---------------------------------------------------------------------------
// URL policy: keep the official site and its sign-in / payment providers
// inside the app; send everything else to the system browser.
// ---------------------------------------------------------------------------

fn is_allowed_host(host: &str) -> bool {
    // Official site and any subdomain.
    if host == "itsukistudyclub.com" || host.ends_with(".itsukistudyclub.com") {
        return true;
    }
    // Payment provider used by the site.
    if host == "stripe.com"
        || host.ends_with(".stripe.com")
        || host.ends_with(".stripe.network")
    {
        return true;
    }
    // Google sign-in and its static assets.
    if host == "google.com"
        || host.ends_with(".google.com")
        || host.ends_with(".googleusercontent.com")
    {
        return true;
    }
    if host.ends_with(".gstatic.com") || host.ends_with(".googleapis.com") {
        return true;
    }
    // Cloudflare bot protection / Turnstile.
    if host == "challenges.cloudflare.com" || host.ends_with(".cloudflare.com") {
        return true;
    }
    // Apple / Microsoft identity providers (in case the site adds them).
    if host == "appleid.apple.com"
        || host == "login.microsoftonline.com"
        || host == "login.live.com"
    {
        return true;
    }
    false
}

fn is_internal(url: &tauri::Url) -> bool {
    match url.scheme() {
        "tauri" | "about" | "data" | "blob" => true,
        "http" | "https" => match url.host_str() {
            Some(h)
                if h.eq_ignore_ascii_case("tauri.localhost")
                    || h.eq_ignore_ascii_case("localhost") =>
            {
                true
            }
            Some(h) => is_allowed_host(&h.to_ascii_lowercase()),
            None => false,
        },
        _ => false,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let nav_handle = app.handle().clone();
            let home: tauri::Url = HOME_URL.parse().expect("valid home url");
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(home))
                .title(APP_NAME)
                .inner_size(430.0, 900.0)
                .user_agent(USER_AGENT)
                .on_navigation(move |url| {
                    if is_internal(url) {
                        true
                    } else {
                        if matches!(url.scheme(), "http" | "https") {
                            let _ = nav_handle.opener().open_url(url.as_str(), None::<&str>);
                        }
                        false
                    }
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Itsuki Study Club");
}
