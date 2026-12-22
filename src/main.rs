// Itsuki Study Club — lightweight native desktop client (Rust + WebView2).
//
// This is a native window around the official site: no content is copied or
// re-hosted, sessions live in the OS WebView2 profile, and every payment,
// subscription and account action is handled by itsukistudyclub.com itself.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::{ElementState, Event, KeyEvent, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::keyboard::{KeyCode, ModifiersState};
use tao::window::{Fullscreen, Icon, Window, WindowBuilder};
use wry::{NewWindowResponse, PageLoadEvent, WebContext, WebView, WebViewBuilder};

const APP_NAME: &str = "Itsuki Study Club";
const HOME_URL: &str = "https://itsukistudyclub.com/";
// Present as a regular desktop Chrome. WebView2's stock user agent carries
// "Edg/..." markers that Google's risk engine treats as an embedded browser
// and rejects after the password step of Google sign-in.
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/159.0.0.0 Safari/537.36";
const MIN_ZOOM: f64 = 0.5;
const MAX_ZOOM: f64 = 2.0;
const ZOOM_STEP: f64 = 0.1;

const ICON_RGBA: &[u8; 256 * 256 * 4] = include_bytes!("../assets/icon_256.rgba");

// ---------------------------------------------------------------------------
// Persisted window state
// ---------------------------------------------------------------------------

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct SavedState {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    maximized: bool,
    zoom: f64,
}

impl Default for SavedState {
    fn default() -> Self {
        Self {
            x: i32::MIN,
            y: i32::MIN,
            width: 1280,
            height: 860,
            maximized: false,
            zoom: 1.0,
        }
    }
}

fn data_dir() -> PathBuf {
    // Diagnostics/testing hook: allow a separate data + WebView2 profile dir
    // so a test instance never touches the user's real session.
    let dir = match std::env::var_os("ITSUKI_DATA_DIR") {
        Some(custom) if !custom.is_empty() => PathBuf::from(custom),
        _ => {
            let base = std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            base.join("ItsukiStudyClub")
        }
    };
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn state_file(dir: &Path) -> PathBuf {
    dir.join("state.json")
}

fn load_state(dir: &Path) -> SavedState {
    std::fs::read_to_string(state_file(dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .map(|mut s: SavedState| {
            s.zoom = clamp_zoom(s.zoom);
            s.width = s.width.max(640);
            s.height = s.height.max(480);
            s
        })
        .unwrap_or_default()
}

fn save_state(dir: &Path, state: &SavedState) {
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = std::fs::write(state_file(dir), json);
    }
}

fn capture_state(window: &Window, zoom: &Cell<f64>, state: &mut SavedState) {
    state.zoom = clamp_zoom(zoom.get());
    state.maximized = window.is_maximized();
    if !state.maximized {
        if let Ok(pos) = window.outer_position() {
            state.x = pos.x;
            state.y = pos.y;
        }
        let size = window.inner_size();
        if size.width > 0 && size.height > 0 {
            state.width = size.width;
            state.height = size.height;
        }
    }
}

fn clamp_zoom(z: f64) -> f64 {
    if z.is_finite() {
        z.clamp(MIN_ZOOM, MAX_ZOOM)
    } else {
        1.0
    }
}

// ---------------------------------------------------------------------------
// Checkout layout fitting
// ---------------------------------------------------------------------------
//
// Stripe's hosted checkout switches from a compact two-column desktop layout
// to a very tall stacked one when its CSS viewport is narrower than 1000px
// (roughly a half-screen snapped window). Once the window format changes to
// that size, the pay button and legal text end up far below the fold.
// For checkout pages only, shrink the page slightly so the CSS viewport stays
// at or above the desktop breakpoint and Stripe keeps the compact layout.

const CHECKOUT_MIN_CSS_WIDTH: f64 = 1010.0;
/// Below this many CSS pixels the two-column layout would have to shrink so
/// much that the tall stacked layout is the better choice.
const CHECKOUT_FIT_FLOOR: f64 = 780.0;

fn is_checkout_url(url: &str) -> bool {
    url.starts_with("https://checkout.stripe.com/")
}

fn effective_zoom(user_zoom: f64, css_width: f64, url: &str) -> f64 {
    let user = clamp_zoom(user_zoom);
    if is_checkout_url(url) && css_width >= CHECKOUT_FIT_FLOOR && css_width < CHECKOUT_MIN_CSS_WIDTH {
        // A smaller zoom gives a wider CSS viewport (css width = physical / zoom).
        user.min(css_width / CHECKOUT_MIN_CSS_WIDTH)
    } else {
        user
    }
}

fn apply_zoom(
    view: &Rc<RefCell<Option<WebView>>>,
    user_zoom: &Rc<Cell<f64>>,
    applied_zoom: &Rc<Cell<f64>>,
    url: &str,
    css_width: f64,
) {
    let wanted = effective_zoom(user_zoom.get(), css_width, url);
    let current = applied_zoom.get();
    if current.is_nan() || (current - wanted).abs() > 0.0005 {
        if let Some(webview) = view.borrow().as_ref() {
            if webview.zoom(wanted).is_ok() {
                applied_zoom.set(wanted);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// URL policy: keep the official site and its sign-in / payment providers
// inside the app; send everything else to the system browser.
// ---------------------------------------------------------------------------

fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let authority = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    // drop credentials and port
    let host = authority.rsplit('@').next().unwrap_or(authority);
    let host = host.split(':').next().unwrap_or(host);
    if host.is_empty() {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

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
    if host == "google.com" || host.ends_with(".google.com") || host.ends_with(".googleusercontent.com") {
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
    if host == "appleid.apple.com" || host == "login.microsoftonline.com" || host == "login.live.com" {
        return true;
    }
    false
}

fn open_in_browser(url: &str) {
    // Only real web links leave the app.
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return;
    }
    let _ = std::process::Command::new("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn();
}

// ---------------------------------------------------------------------------
// Single instance + focus existing window
// ---------------------------------------------------------------------------

#[cfg(windows)]
unsafe fn focus_existing_instance(debug: bool) -> bool {
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SW_RESTORE, SetForegroundWindow, ShowWindow,
    };

    let mutex = if debug {
        "Local\\ItsukiStudyClubDesktopDebug\0"
    } else {
        "Local\\ItsukiStudyClubDesktop\0"
    };
    let name: Vec<u16> = mutex.encode_utf16().collect();
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if handle.is_null() {
        return false;
    }
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        if debug {
            return false;
        }
        let title: Vec<u16> = "Itsuki Study Club\0".encode_utf16().collect();
        let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
        if !hwnd.is_null() {
            unsafe {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
        }
        return true;
    }
    false
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

fn main() {
    // Diagnostics hook: ITSUKI_DEBUG_PORT=9222 exposes the WebView2 over the
    // Chrome DevTools Protocol for inspecting/troubleshooting layout issues.
    let debug_port = std::env::var("ITSUKI_DEBUG_PORT")
        .ok()
        .filter(|p| !p.is_empty());

    #[cfg(windows)]
    {
        // SAFETY: called once at startup before any other thread exists.
        if unsafe { focus_existing_instance(debug_port.is_some()) } {
            return;
        }
    }

    let dir = data_dir();
    let mut saved = load_state(&dir);
    let zoom = Rc::new(Cell::new(clamp_zoom(saved.zoom)));

    let event_loop = EventLoop::new();

    let icon = Icon::from_rgba(ICON_RGBA.to_vec(), 256, 256).ok();
    let mut builder = WindowBuilder::new()
        .with_title(APP_NAME)
        .with_inner_size(LogicalSize::new(saved.width as f64, saved.height as f64))
        .with_min_inner_size(LogicalSize::new(880.0, 600.0))
        .with_window_icon(icon);
    if saved.x != i32::MIN && saved.y != i32::MIN {
        builder = builder.with_position(PhysicalPosition::new(saved.x, saved.y));
    }
    let window = builder.build(&event_loop).expect("failed to create window");
    if saved.maximized {
        window.set_maximized(true);
    }

    // Shared handle so handlers can reach the webview after it exists.
    let view: Rc<RefCell<Option<WebView>>> = Rc::new(RefCell::new(None));
    // Keep the WebContext alive for the lifetime of the app.
    let mut context = Box::new(WebContext::new(Some(dir.join("webview2"))));

    // Viewport and navigation tracking for the checkout layout fit.
    let css_width = Rc::new(Cell::new(
        window.inner_size().width as f64 / window.scale_factor(),
    ));
    let current_url = Rc::new(RefCell::new(String::from(HOME_URL)));
    let applied_zoom = Rc::new(Cell::new(f64::NAN)); // NaN = not applied yet

    let view_load = Rc::clone(&view);
    let zoom_load = Rc::clone(&zoom);
    let zoom_applied_load = Rc::clone(&applied_zoom);
    let css_width_load = Rc::clone(&css_width);
    let url_nav = Rc::clone(&current_url);
    let url_load = Rc::clone(&current_url);
    let (title_tx, title_rx) = std::sync::mpsc::channel::<String>();

    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(HOME_URL)
        .with_user_agent(USER_AGENT)
        // White canvas, like a normal browser. Stripe Checkout leaves its page
        // background transparent, so a dark tint here paints the whole
        // checkout page black around the white summary panel and makes it
        // look broken (cut-off white boxes). The site itself paints its own
        // dark background, so white is only visible where a page has none.
        .with_background_color((255, 255, 255, 255))
        .with_devtools(cfg!(debug_assertions) || debug_port.is_some())
        .with_navigation_handler(move |url| {
            if url.starts_with("about:") {
                return true;
            }
            let allowed = url
                .starts_with("https://")
                .then(|| host_of(&url))
                .flatten()
                .map(|h| is_allowed_host(&h))
                .unwrap_or(false);
            if allowed {
                *url_nav.borrow_mut() = url;
                true
            } else {
                open_in_browser(&url);
                false
            }
        })
        .with_new_window_req_handler(|url, _features| {
            // Popups that belong to the app's own flows (Google Identity
            // Services, Stripe checkout/Link, bot checks) must open as real
            // WebView2 popups sharing the profile: OAuth popups talk back to
            // their opener with window.opener.postMessage, which breaks if
            // they are redirected into the main view. Everything else goes
            // to the system browser.
            if url.starts_with("https://") {
                if let Some(host) = host_of(&url) {
                    if is_allowed_host(&host) {
                        return NewWindowResponse::Allow;
                    }
                }
            }
            open_in_browser(&url);
            NewWindowResponse::Deny
        })
        .with_on_page_load_handler(move |event, url| {
            if matches!(event, PageLoadEvent::Finished) {
                // Prefer the URL reported by the load event when it is a
                // checkout page (covers redirects); otherwise use the last
                // main navigation so non-checkout pages reset any fit zoom.
                let target = if is_checkout_url(&url) {
                    url
                } else {
                    url_load.borrow().clone()
                };
                let css = css_width_load.get();
                apply_zoom(&view_load, &zoom_load, &zoom_applied_load, &target, css);
            }
        })
        .with_document_title_changed_handler(move |title| {
            let _ = title_tx.send(title);
        });

    #[cfg(windows)]
    let builder = {
        use wry::WebViewBuilderExtWindows;
        match &debug_port {
            Some(port) => builder.with_additional_browser_args(format!(
                "--remote-debugging-port={port} --remote-allow-origins=http://127.0.0.1:{port}"
            )),
            None => builder,
        }
    };

    match builder.build(&window) {
        Ok(webview) => {
            *view.borrow_mut() = Some(webview);
        }
        Err(err) => {
            eprintln!("Itsuki Study Club: no se pudo iniciar WebView2: {err}");
            return;
        }
    }

    let mut modifiers = ModifiersState::empty();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    capture_state(&window, &zoom, &mut saved);
                    save_state(&dir, &saved);
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    let width = window.inner_size().width as f64 / window.scale_factor();
                    css_width.set(width);
                    apply_zoom(
                        &view,
                        &zoom,
                        &applied_zoom,
                        &current_url.borrow(),
                        width,
                    );
                }
                WindowEvent::ModifiersChanged(m) => modifiers = m,
                WindowEvent::KeyboardInput {
                    event:
                        KeyEvent {
                            physical_key,
                            state: ElementState::Pressed,
                            ..
                        },
                    ..
                } => {
                    let ctrl = modifiers.control_key();
                    match physical_key {
                        KeyCode::F5 => {
                            if let Some(w) = view.borrow().as_ref() {
                                let _ = w.reload();
                            }
                        }
                        KeyCode::KeyR if ctrl => {
                            if let Some(w) = view.borrow().as_ref() {
                                let _ = w.reload();
                            }
                        }
                        KeyCode::F11 => {
                            if window.fullscreen().is_some() {
                                window.set_fullscreen(None);
                            } else {
                                window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                            }
                        }
                        KeyCode::Escape => {
                            if window.fullscreen().is_some() {
                                window.set_fullscreen(None);
                            }
                        }
                        KeyCode::Equal if ctrl => {
                            let z = clamp_zoom(zoom.get() + ZOOM_STEP);
                            zoom.set(z);
                            apply_zoom(
                                &view,
                                &zoom,
                                &applied_zoom,
                                &current_url.borrow(),
                                css_width.get(),
                            );
                        }
                        KeyCode::Minus if ctrl => {
                            let z = clamp_zoom(zoom.get() - ZOOM_STEP);
                            zoom.set(z);
                            apply_zoom(
                                &view,
                                &zoom,
                                &applied_zoom,
                                &current_url.borrow(),
                                css_width.get(),
                            );
                        }
                        KeyCode::Digit0 if ctrl => {
                            zoom.set(1.0);
                            apply_zoom(
                                &view,
                                &zoom,
                                &applied_zoom,
                                &current_url.borrow(),
                                css_width.get(),
                            );
                        }
                        KeyCode::KeyQ if ctrl => {
                            capture_state(&window, &zoom, &mut saved);
                            save_state(&dir, &saved);
                            *control_flow = ControlFlow::Exit;
                        }
                        _ => {}
                    }
                }
                _ => {}
            },
            Event::MainEventsCleared => {
                while let Ok(title) = title_rx.try_recv() {
                    let title = title.trim();
                    if title.is_empty() || title.contains("Itsuki") {
                        window.set_title(if title.is_empty() { APP_NAME } else { title });
                    } else {
                        window.set_title(&format!("{title} · {APP_NAME}"));
                    }
                }
            }
            _ => {}
        }
        // Keep the WebContext alive until the loop ends.
        let _ = &context;
    });
}
