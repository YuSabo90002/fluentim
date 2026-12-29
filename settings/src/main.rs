//! The settings app of fluentim: shows the everyday keys of `config.txt` and
//! writes the one that is changed, and registers words in `words.tsv`. The IME
//! reads the files again at the next
//! key, so the two do not talk to each other. docs/settings-ui-plan.md.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod file;
mod ime;
mod store;
mod view;
mod words;

use gpui_kit::component::{TitleBar, set_locale};
use gpui_kit::{AppContext as _, WindowBounds, WindowOptions, px, size};

fn main() {
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(|cx| {
        gpui_kit::init(cx);
        set_locale("ja");
        cx.set_global(store::Store::new(fluentim_paths::config_file(), fluentim_paths::words_file()));
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(820.), px(600.)), cx)),
            window_min_size: Some(size(px(560.), px(400.))),
            titlebar: Some(gpui_kit::TitlebarOptions { title: Some("fluentim の設定".into()), ..TitleBar::title_bar_options() }),
            app_id: Some("fluentim-settings".into()),
            ..Default::default()
        };
        let window = gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| view::SettingsWindow::new(window, cx)));
        cx.spawn(async move |_| {
            if let Err(e) = window.await {
                fail(&format!("設定の窓を開けませんでした。グラフィックスのドライバーを確かめてください。\n\n{e:#}"));
            }
        })
        .detach();
    });
}

/// Shows why the app cannot run, and ends it.
fn fail(message: &str) -> ! {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        // SAFETY: both strings end with NUL and outlive the call.
        unsafe { MessageBoxW(std::ptr::null_mut(), wide(message).as_ptr(), wide("fluentim の設定").as_ptr(), MB_OK | MB_ICONERROR) };
    }
    eprintln!("fluentim-settings: {message}");
    std::process::exit(1)
}
