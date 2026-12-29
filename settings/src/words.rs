//! The page of the words the user registered (`words.tsv`).

use fluentim_config::words::{ADJECTIVE, UserWord, check_word};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _,
    alert::Alert,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    h_flex,
    input::{Input, InputEvent, InputState},
    label::Label,
    v_flex,
};
use gpui_kit::{prelude::*, *};

use crate::ime;
use crate::store::{Change, Store};

/// A reading up to this long also matches many other words.
const SHORT: usize = 2;
const ROW: Pixels = px(40.);

pub struct Words {
    reading: Entity<InputState>,
    surface: Entity<InputState>,
    adjective: bool,
    /// The registered word the fields change; `None` to register a new one.
    editing: Option<UserWord>,
    /// Why the word was not saved.
    error: Option<String>,
    _subscriptions: Vec<Subscription>,
}

fn is_composing(input: &Entity<InputState>, window: &mut Window, cx: &mut App) -> bool {
    input.update(cx, |input, cx| input.marked_text_range(window, cx).is_some())
}

impl Words {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let reading = cx.new(|cx| InputState::new(window, cx).placeholder("例: ふるえんと"));
        let surface = cx.new(|cx| InputState::new(window, cx).placeholder("例: fluentim"));
        let subscriptions = [&reading, &surface]
            .map(|input| {
                cx.subscribe_in(input, window, |this, input, event: &InputEvent, window, cx| match event {
                    InputEvent::Blur => cx.spawn(async |_, _| ime::cancel_composition()).detach(),
                    InputEvent::PressEnter { .. } if !is_composing(input, window, cx) => {
                        if *input == this.reading {
                            this.surface.update(cx, |input, cx| input.focus(window, cx));
                        } else {
                            this.save(window, cx);
                        }
                    }
                    InputEvent::Change => {
                        this.error = None;
                        cx.notify();
                    }
                    _ => {}
                })
            })
            .into();
        Words { reading, surface, adjective: false, editing: None, error: None, _subscriptions: subscriptions }
    }

    /// Fills the fields from `word` to change it, or empties them for a new one.
    fn edit(&mut self, word: Option<UserWord>, window: &mut Window, cx: &mut Context<Self>) {
        let (reading, surface) = word.as_ref().map_or_else(Default::default, |w| (w.reading.clone(), w.surface.clone()));
        self.reading.update(cx, |input, cx| {
            input.set_value(reading, window, cx);
            input.focus(window, cx);
        });
        self.surface.update(cx, |input, cx| input.set_value(surface, window, cx));
        self.adjective = word.as_ref().is_some_and(|w| w.adjective);
        self.editing = word;
        self.error = None;
        cx.notify();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (reading, surface) = (self.reading.read(cx).value(), self.surface.read(cx).value());
        let saved = check_word(&reading, &surface, self.adjective).and_then(|word| {
            let change = match &self.editing {
                Some(old) => Change::Replace(old, &word),
                None => Change::Add(&word),
            };
            cx.global_mut::<Store>().change_words(change)
        });
        match saved {
            Ok(()) => self.edit(None, window, cx),
            Err(e) => self.error = Some(e),
        }
        cx.notify();
    }

    fn remove(&mut self, word: &UserWord, window: &mut Window, cx: &mut Context<Self>) {
        let removed = cx.global_mut::<Store>().change_words(Change::Remove(word));
        if removed.is_ok() && self.editing.as_ref() == Some(word) {
            self.edit(None, window, cx);
        }
        self.error = removed.err();
        cx.notify();
    }

    fn form(&self, locked: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let field = |label: &'static str, input: &Entity<InputState>| {
            h_flex()
                .gap_3()
                .child(Label::new(label).w(px(48.)))
                .child(div().flex_1().child(Input::new(input).aria_label(label).disabled(locked)))
        };
        let editing = self.editing.is_some();
        let reading = self.reading.read(cx).value();
        let short = matches!(reading.trim().chars().count(), 1..=SHORT);
        v_flex()
            .gap_3()
            .child(field("読み", &self.reading))
            .child(field("単語", &self.surface))
            .child(
                Checkbox::new("adjective")
                    .label("形容詞として活用する（「めろい」→「メロい」で、「メロくて」なども出ます）")
                    .checked(self.adjective)
                    .disabled(locked)
                    .on_change(cx.listener(|this, checked: &bool, _, cx| {
                        this.adjective = *checked;
                        this.error = None;
                        cx.notify();
                    })),
            )
            .when(short, |this| {
                this.child(
                    Label::new("読みが短いと、同じ読みのほかの言葉も、この単語に変わりやすくなります。")
                        .text_sm()
                        .text_color(cx.theme().warning),
                )
            })
            .children(self.error.clone().map(|e| Alert::error("word-error", e)))
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("save-word")
                            .label(if editing { "変更を保存" } else { "登録" })
                            .primary()
                            .disabled(locked)
                            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
                    )
                    .when(editing, |this| {
                        this.child(
                            Button::new("cancel-word")
                                .label("やめる")
                                .outline()
                                .on_click(cx.listener(|this, _, window, cx| this.edit(None, window, cx))),
                        )
                    }),
            )
    }

    /// The words of `rows`, the last registered first.
    fn rows(&mut self, rows: std::ops::Range<usize>, _: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let store = cx.global::<Store>();
        let locked = store.words_locked.is_some();
        let words: Vec<(usize, UserWord)> =
            rows.filter_map(|i| Some((i, store.words.iter().rev().nth(i)?.clone()))).collect();
        words
            .into_iter()
            .map(|(i, word)| {
                let name = format!("{} {}", word.reading, word.surface);
                let (change, gone) = (word.clone(), word.clone());
                h_flex()
                    .h(ROW)
                    .w_full()
                    .gap_3()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .when(self.editing.as_ref() == Some(&word), |this| this.bg(cx.theme().accent))
                    .child(div().flex_1().min_w_0().truncate().child(word.reading))
                    .child(div().flex_1().min_w_0().truncate().child(word.surface))
                    .child(div().w(px(56.)).text_sm().text_color(cx.theme().muted_foreground).children(word.adjective.then_some(ADJECTIVE)))
                    .child(
                        Button::new(("edit-word", i))
                            .label("編集")
                            .accessibility_label(format!("{name} を編集"))
                            .ghost()
                            .small()
                            .disabled(locked)
                            .on_click(cx.listener(move |this, _, window, cx| this.edit(Some(change.clone()), window, cx))),
                    )
                    .child(
                        Button::new(("remove-word", i))
                            .label("削除")
                            .accessibility_label(format!("{name} を削除"))
                            .ghost()
                            .small()
                            .disabled(locked)
                            .on_click(cx.listener(move |this, _, window, cx| this.remove(&gone, window, cx))),
                    )
                    .into_any_element()
            })
            .collect()
    }
}

impl Render for Words {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let store = cx.global::<Store>();
        let (count, skipped, locked) = (store.words.len(), store.words_skipped, store.words_locked.clone());
        v_flex()
            .w_full()
            .gap_4()
            .child(self.form(locked.is_some(), cx))
            .children(locked.map(|reason| Alert::warning("words-locked", reason)))
            .when(skipped > 0, |this| {
                this.child(Alert::warning("words-skipped", format!("words.tsv に、読めないので使っていない行が {skipped} 行あります。")))
            })
            .child(Label::new(format!("登録した単語（{count} 語）")).text_sm().text_color(cx.theme().muted_foreground))
            .when(count > 0, |this| {
                // Short lists take their own height; long ones scroll.
                this.child(uniform_list("words", count, cx.processor(Self::rows)).w_full().h(ROW * count.min(7) as f32))
            })
    }
}
