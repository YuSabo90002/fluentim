//! The window: one page per topic, one row per key.

use std::time::Duration;

use fluentim_config::VERSION;
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, Theme, TitleBar,
    alert::Alert,
    button::Button,
    input::{Input, InputEvent, InputState},
    setting::{RenderOptions, SettingField, SettingGroup, SettingItem, SettingPage, Settings},
    v_flex,
};
use gpui_kit::{prelude::*, *};

use crate::ime;
use crate::store::{self, Store};
use crate::words::Words;

const SAVE_AFTER: Duration = Duration::from_millis(800);
const REPOSITORY: &str = "https://github.com/YuSabo90002/fluentim";

pub struct SettingsWindow {
    /// `log_exclude`: saved on Enter, when the field loses the focus and
    /// [`SAVE_AFTER`] the last change, but never while the input method
    /// composes, so that no half-converted name reaches the file.
    exclude: Entity<InputState>,
    /// Saves `exclude` after a pause; a new change replaces it.
    save_later: Task<()>,
    words: Entity<Words>,
    _subscriptions: Vec<Subscription>,
}

/// The first of the usual Japanese fonts that is installed, for the whole
/// window: a fallback chosen per character may be a Chinese font. On Linux
/// gpui 0.3.0 draws a variable font (Noto Sans CJK's) in its thinnest weight;
/// zed-industries/gpui#359 fixes that after 0.3.0.
fn japanese_font(cx: &App) -> Option<SharedString> {
    let usual: &[&str] = if cfg!(windows) {
        &["Yu Gothic UI", "Meiryo UI"]
    } else {
        &["Noto Sans CJK JP", "Noto Sans JP", "Source Han Sans JP", "IBM Plex Sans JP", "BIZ UDPGothic", "IPAexGothic", "VL PGothic", "TakaoPGothic"]
    };
    let installed = cx.text_system().all_font_names();
    usual.iter().find(|name| installed.iter().any(|f| f == *name)).map(|name| SharedString::from(*name))
}

/// `log_exclude` as shown in its field.
fn exclude_text(cx: &App) -> String {
    cx.global::<Store>().settings.log.exclude.join(", ")
}

impl SettingsWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Theme::sync_system_appearance(Some(window), cx);
        if let Some(font) = japanese_font(cx) {
            Theme::update(cx, |theme| theme.font_family = font);
        }
        let shown = exclude_text(cx);
        let exclude = cx.new(|cx| InputState::new(window, cx).placeholder("例: slack, discord").default_value(shown));
        let subscriptions = vec![
            cx.subscribe_in(&exclude, window, |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Blur => {
                    this.save_exclude(window, cx);
                    cx.spawn(async |_, _| ime::cancel_composition()).detach();
                }
                InputEvent::PressEnter { .. } => this.save_exclude(window, cx),
                InputEvent::Change => {
                    this.save_later = cx.spawn_in(window, async move |this, cx| {
                        cx.background_executor().timer(SAVE_AFTER).await;
                        let _ = this.update_in(cx, |this, window, cx| {
                            // Ending the composition is a change of its own.
                            if !this.is_composing(window, cx) {
                                this.store_exclude(cx);
                            }
                        });
                    });
                }
                InputEvent::Focus => {}
            }),
            // The file may have been edited while another window was in front.
            cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    cx.global_mut::<Store>().reload();
                    if !this.exclude.focus_handle(cx).is_focused(window) {
                        this.show_exclude(window, cx);
                    }
                    cx.notify();
                }
            }),
            cx.observe_window_appearance(window, |_, window, cx| Theme::sync_system_appearance(Some(window), cx)),
        ];
        let words = cx.new(|cx| Words::new(window, cx));
        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            let _ = this.update(cx, |this, cx| this.save_exclude(window, cx));
            true
        });
        SettingsWindow { exclude, save_later: Task::ready(()), words, _subscriptions: subscriptions }
    }

    /// Puts the saved value into the field.
    fn show_exclude(&self, window: &mut Window, cx: &mut Context<Self>) {
        let saved = exclude_text(cx);
        if self.exclude.read(cx).value() != saved {
            self.exclude.update(cx, |input, cx| input.set_value(saved, window, cx));
        }
    }

    fn is_composing(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.exclude.update(cx, |input, cx| input.marked_text_range(window, cx).is_some())
    }

    /// Writes what the field holds, if it is another list than the saved one.
    /// Returns whether it is saved now.
    fn store_exclude(&self, cx: &mut Context<Self>) -> bool {
        // A Japanese input method types 、 and ， where the file needs a comma.
        let typed = self.exclude.read(cx).value().replace(['、', '，'], ",");
        let names: Vec<&str> = typed.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
        let value = names.join(", ");
        if value == exclude_text(cx) {
            return true;
        }
        store::change("log_exclude", (!value.is_empty()).then_some(value.as_str()), cx);
        cx.global::<Store>().error.is_none()
    }

    /// The same, and shows the list as saved. A refused one stays in the
    /// field, to be corrected.
    fn save_exclude(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.save_later = Task::ready(());
        if self.store_exclude(cx) {
            self.show_exclude(window, cx);
        }
    }

    fn pages(&self, cx: &App) -> Vec<SettingPage> {
        let store = cx.global::<Store>();
        let locked = store.locked.is_some();
        let marginal = store.settings.value("judgment").as_deref() == Some("marginal");
        let row = move |title: &'static str, field: SettingField<SharedString>, description: &'static str| {
            SettingItem::new(title, field).description(description).disabled(locked)
        };
        let switch_row = move |title: &'static str, key: &'static str, on: &'static str, off: &'static str, description: &'static str| {
            SettingItem::new(title, switch(key, on, off)).description(description).disabled(locked)
        };

        let input = SettingPage::new("入力").resettable(!locked).icon(IconName::Settings2).default_open(true).group(SettingGroup::new().items([
            row(
                "確定の早さ",
                choice("hold", &[("1", "1（早い）"), ("2", "2"), ("3", "3"), ("4", "4（遅い）")]),
                if marginal {
                    "config.txt に judgment = marginal があるので、この設定は使われません。"
                } else {
                    "後ろに何文節そろったら確定するか。小さいほど早く確定し、大きいほど後ろの文脈を見て直せます。"
                },
            )
            .disabled(locked || marginal),
            switch_row("読点で確定する", "comma", "period", "attach", "「、」を打つと、句点と同じように、そこまでを次の打鍵で確定します。"),
            switch_row(
                "編集モード",
                "edit",
                "on",
                "off",
                "候補を出しているとき（Ctrl+J）に BackSpace を押すと、選んでいる範囲を読みに戻して直せます。オフのときは Esc と同じです。",
            ),
        ]));

        let words = self.words.clone();
        let words = SettingPage::new("単語登録")
            .resettable(false)
            .icon(IconName::CaseSensitive)
            .description("登録した単語を変換に使います。次に打つ文字から効きます。")
            .group(SettingGroup::new().item(SettingItem::render(move |_: &RenderOptions, _: &mut Window, _: &mut App| words.clone())));

        let exclude = self.exclude.clone();
        let exclude_field = SettingField::render(move |options: &RenderOptions, _: &mut Window, _: &mut App| {
            Input::new(&exclude).aria_label("覚えないアプリ").disabled(options.is_disabled()).with_size(options.size()).w_full()
        });
        let input_state = self.exclude.clone();
        let exclude_field = exclude_field.on_reset(
            |cx| !cx.global::<Store>().settings.log.exclude.is_empty(),
            move |window, cx| {
                store::change("log_exclude", None, cx);
                let saved = exclude_text(cx);
                input_state.update(cx, |input, cx| input.set_value(saved, window, cx));
            },
        );
        let mut privacy = SettingPage::new("学習とプライバシー")
            .resettable(!locked)
            .icon(IconName::BookOpen)
            .group(SettingGroup::new().title("学習").item(switch_row(
                "変換を学習する",
                "learn",
                "on",
                "off",
                "確定した結果をこのパソコンの中だけに覚え、変換に使います。オフの間は、覚えたものも使いません。",
            )))
            .group(SettingGroup::new().title("覚える範囲").items([
                SettingItem::new("覚えないアプリ", exclude_field)
                    .description("学習も入力ログの記録もしないアプリの名前。カンマで区切ります。端末とパスワード管理のアプリは、書かなくても除かれます。")
                    .layout(Axis::Vertical)
                    .disabled(locked),
                switch_row(
                    "名前の分からないアプリでも覚える",
                    "log_unknown_apps",
                    "on",
                    "off",
                    "アプリの名前が分からない場面でも、学習と、入力ログ（オンのとき）の記録をします。",
                ),
            ]));
        if cfg!(not(windows)) {
            privacy = privacy.group(SettingGroup::new().title("入力ログ").items([
                switch_row(
                    "入力ログを残す",
                    "log",
                    "on",
                    "off",
                    "打った内容と変換の結果を、このパソコンの中のファイルに記録します。変換の誤りを調べるためのもので、普段はオフのままで使えます。",
                ),
                switch_row("英語のつづりも残す", "log_english", "on", "off", "入力ログに、英語の語のつづりと打鍵も残します。オフのときは文字数だけです。"),
                switch_row("XIM のアプリでも覚える", "log_xim", "on", "off", "XIM でつながる古いアプリでも、学習と、入力ログ（オンのとき）の記録をします。"),
            ]));
        }

        #[allow(unused_mut)]
        let mut pages = vec![input, words];
        #[cfg(windows)]
        pages.push(SettingPage::new("表示").resettable(!locked).icon(IconName::Palette).group(SettingGroup::new().item(row(
            "確定前の文字の見え方",
            choice("pending", &[("color", "青い文字と点線"), ("bracket", "〔 〕で囲む")]),
            "まだ確定していない部分の見せ方です。",
        ))));
        pages.push(privacy);
        pages.push(about());
        pages
    }
}

/// A switch for a key with two values.
fn switch(key: &'static str, on: &'static str, off: &'static str) -> SettingField<bool> {
    SettingField::switch(
        move |cx: &App| cx.global::<Store>().settings.value(key).as_deref() == Some(on),
        move |checked: bool, cx: &mut App| store::change(key, Some(if checked { on } else { off }), cx),
    )
    .on_reset(move |cx| cx.global::<Store>().is_changed(key), move |_, cx| store::change(key, None, cx))
}

/// A menu for a key with a few values, `(value, label)`.
fn choice(key: &'static str, options: &[(&'static str, &'static str)]) -> SettingField<SharedString> {
    SettingField::dropdown(
        options.iter().map(|(value, label)| ((*value).into(), (*label).into())).collect(),
        move |cx: &App| cx.global::<Store>().settings.value(key).unwrap_or_default().into(),
        move |value: SharedString, cx: &mut App| store::change(key, Some(&value), cx),
    )
    .on_reset(move |cx| cx.global::<Store>().is_changed(key), move |_, cx| store::change(key, None, cx))
}

fn about() -> SettingPage {
    let button = |id: &'static str, label: &'static str, open: fn(&mut App)| {
        SettingField::render(move |options: &RenderOptions, _: &mut Window, _: &mut App| {
            Button::new(id).label(label).outline().with_size(options.size()).on_click(move |_, _, cx| open(cx))
        })
    };
    SettingPage::new("情報").icon(IconName::Info).resettable(false).group(SettingGroup::new().items([
        SettingItem::new("バージョン", SettingField::render(|_: &RenderOptions, _: &mut Window, _: &mut App| VERSION)),
        SettingItem::new(
            "設定ファイル",
            button("open-config", "フォルダーを開く", |cx| {
                if let Some(path) = cx.global::<Store>().path() {
                    // The folder is not there before the first change.
                    match path.parent() {
                        Some(dir) if !path.exists() && dir.exists() => cx.open_with_system(dir),
                        _ => cx.reveal_path(path),
                    }
                }
            }),
        )
        .description("ここにない細かい設定は、config.txt をエディタで書き換えます。"),
        SettingItem::new("ライセンスと使い方", button("open-repository", "GitHub を開く", |cx| cx.open_url(REPOSITORY)))
            .description("fluentim は MIT ライセンスです。"),
    ]))
}

impl Render for SettingsWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let store = cx.global::<Store>();
        let locked = store.locked.clone();
        let error = store.error.clone().filter(|_| locked.is_none());
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .child(TitleBar::new().child("fluentim の設定"))
            .children(locked.map(|reason| Alert::warning("locked", reason).banner()))
            .children(error.map(|reason| {
                Alert::error("error", format!("保存できませんでした: {reason}")).banner().on_close(|_, _, cx| {
                    cx.global_mut::<Store>().error = None;
                    cx.refresh_windows();
                })
            }))
            .child(
                // No search: its field would need the same care as `exclude` on Windows (ime.rs).
                div().flex_1().min_h_0().child(Settings::new("settings").searchable(false).sidebar_width(px(200.)).pages(self.pages(cx))),
            )
    }
}
