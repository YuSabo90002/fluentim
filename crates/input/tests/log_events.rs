//! The state machine hands what happened to the log layer as
//! events in order (`take_log_events`): flushed pieces with their keystrokes and
//! trigger, reselected candidates, edit mode, BackSpace passed on, and boundaries. It
//! changes nothing else (what flushes, the preedit, the left context).

mod support;

use fluentim_input::{
    BoundaryCause, FlushPiece, FlushTrigger, InputMachine, Key, LogEvent, Mode, PREEDIT_MAX_BYTES,
    Punct, SPACE,
};
use support::*;

/// A machine and its judge that collect, after every step, the flushed text and the
/// log events, checking at each step that the `Flush` surfaces joined equal the text
/// `take_commit` returned joined, and that keystrokes are printable ASCII or U+3000.
struct Rec {
    m: InputMachine,
    j: Mock,
    /// Flushed text and events not yet taken by the test.
    out: String,
    events: Vec<LogEvent>,
    /// Everything since the start, for the invariant.
    all_out: String,
    all_events: Vec<LogEvent>,
}

impl Rec {
    fn new(m: InputMachine, j: Mock) -> Rec {
        Rec { m, j, out: String::new(), events: Vec::new(), all_out: String::new(), all_events: Vec::new() }
    }

    fn drain(&mut self) {
        let (out, events) = (self.m.take_commit(), self.m.take_log_events());
        self.out.push_str(&out);
        self.all_out.push_str(&out);
        self.events.extend(events.iter().cloned());
        self.all_events.extend(events);
        assert_invariant(&self.all_events, &self.all_out);
    }

    fn key(&mut self, k: Key) -> bool {
        let r = self.m.handle(k);
        self.drain();
        r
    }

    fn settle(&mut self) {
        settle(&mut self.m, &mut self.j);
        self.drain();
    }

    /// Types `keys`, judging to completion after each.
    fn typ(&mut self, keys: &str) {
        for c in keys.chars() {
            self.key(key_of(c));
            self.settle();
        }
    }

    /// Types `keys` without judging.
    fn raw(&mut self, keys: &str) {
        for c in keys.chars() {
            self.key(key_of(c));
        }
    }

    fn commit_all(&mut self) {
        self.m.commit_all();
        self.drain();
    }

    /// Takes the events collected so far.
    fn take(&mut self) -> Vec<LogEvent> {
        std::mem::take(&mut self.events)
    }

    /// Takes the flushed text collected so far.
    fn text(&mut self) -> String {
        std::mem::take(&mut self.out)
    }
}

fn assert_invariant(events: &[LogEvent], out: &str) {
    let joined: String = flushes(events).iter().map(|p| p.surface.as_str()).collect();
    assert_eq!(joined, out, "Flush surfaces differ from take_commit in {events:?}");
    for p in flushes(events) {
        assert!(p.keys.chars().all(|c| c.is_ascii_graphic() || c == SPACE), "keys of {p:?}");
    }
}

fn flushes(events: &[LogEvent]) -> Vec<&FlushPiece> {
    events
        .iter()
        .filter_map(|e| match e {
            LogEvent::Flush(p) => Some(p),
            _ => None,
        })
        .collect()
}

fn piece(surface: &str, reading: &str, keys: &str, english: bool, trigger: FlushTrigger) -> LogEvent {
    LogEvent::Flush(FlushPiece {
        surface: surface.to_string(),
        reading: reading.to_string(),
        keys: keys.to_string(),
        english,
        trigger,
    })
}

/// The event kinds, without the flushed pieces' contents.
fn kinds(events: &[LogEvent]) -> Vec<String> {
    events
        .iter()
        .map(|e| match e {
            LogEvent::Flush(p) => format!("Flush({:?})", p.trigger),
            LogEvent::Reselect { .. } => "Reselect".to_string(),
            other => format!("{other:?}"),
        })
        .collect()
}

fn boundaries(events: &[LogEvent]) -> usize {
    events.iter().filter(|e| matches!(e, LogEvent::Boundary(_))).count()
}

fn held1() -> InputMachine {
    machine_with(config(Punct::Attach, 1, 1))
}

/// AC1: the events drain; a second call right after is empty.
#[test]
fn take_log_events_drains() {
    let mut m = machine();
    type_keys(&mut m, "kyou");
    m.commit_all();
    let first = m.take_log_events();
    assert!(!first.is_empty());
    assert!(m.take_log_events().is_empty());
    assert_eq!(m.take_commit(), "きょう");
    assert!(m.take_log_events().is_empty());
}

/// SC1, E5: the events of one machine are in the order they happened, across keys.
#[test]
fn events_are_in_order() {
    let mut r = Rec::new(machine(), Mock::new(&[]));
    assert!(!r.key(Key::Backspace));
    r.raw("kyou");
    assert!(!r.key(Key::Enter));
    assert!(!r.key(Key::Left));
    r.raw("ka");
    r.commit_all();
    assert_eq!(
        kinds(&r.take()),
        [
            "PassBackspace",
            "Flush(Enter)",
            "Boundary(Enter)",
            "Boundary(Move)",
            "Flush(CommitAll)",
            "Boundary(CommitAll)"
        ]
    );
    assert_eq!(r.text(), "きょうか");
}

/// SC1, AC3: a judgment flushing two segments at clean keystroke cuts gives two pieces,
/// each with its own reading, surface and keystrokes.
#[test]
fn judgment_flush_is_split_by_segment() {
    let words = Mock::new(&[
        ("わたし", "私", SURE),
        ("は", "は", SURE),
        ("ねこ", "猫", SURE),
        ("が", "が", SURE),
        ("すき", "好き", SURE),
        ("です", "です", SURE),
    ]);
    let mut r = Rec::new(machine(), words);
    r.raw("watasihanekogasukidesu");
    r.settle();
    assert_eq!(r.text(), "私は");
    assert_eq!(
        r.take(),
        [
            piece("私", "わたし", "watasi", false, FlushTrigger::Judgment),
            piece("は", "は", "ha", false, FlushTrigger::Judgment),
        ]
    );

    // AC3 example: 今日 / は.
    let words = Mock::new(&[("きょう", "今日", SURE), ("は", "は", SURE), ("ねこ", "猫", SURE), ("が", "が", SURE)]);
    let mut r = Rec::new(held1(), words);
    r.raw("kyouhanekoga");
    r.settle();
    assert_eq!(r.text(), "今日は");
    assert_eq!(
        r.take(),
        [
            piece("今日", "きょう", "kyou", false, FlushTrigger::Judgment),
            piece("は", "は", "ha", false, FlushTrigger::Judgment),
        ]
    );
}

/// AC3: a table row that crosses a segment boundary (`kit|te`: っ and て both from
/// `tte`) keeps the segments it crosses in one piece.
#[test]
fn a_table_row_across_segments_is_one_piece() {
    let words = Mock::new(&[("きっ", "切っ", SURE), ("て", "て", SURE), ("ねこ", "猫", SURE), ("が", "が", SURE)]);
    let mut r = Rec::new(held1(), words);
    r.raw("kittenekoga");
    r.settle();
    assert_eq!(r.text(), "切って");
    assert_eq!(r.take(), [piece("切って", "きって", "kitte", false, FlushTrigger::Judgment)]);
}

/// AC3: the unresolved romaji carried over by a flush (`kitt|e`) starts the flushed
/// piece's keystrokes and the next piece's too; no keystroke is lost.
#[test]
fn carried_romaji_may_overlap_the_next_piece() {
    let words = Mock::new(&[("きっ", "切っ", SURE), ("て", "て", SURE)]);
    let mut r = Rec::new(machine(), words);
    r.typ("kitte");
    assert!(r.key(Key::Approve));
    assert_eq!(r.text(), "切っ");
    assert_eq!(r.take(), [piece("切っ", "きっ", "kitt", false, FlushTrigger::Approve)]);
    assert_eq!(r.m.preedit().text, "て");
    assert!(!r.key(Key::Enter));
    assert_eq!(r.text(), "て");
    assert_eq!(
        r.take(),
        [piece("て", "て", "te", false, FlushTrigger::Enter), LogEvent::Boundary(BoundaryCause::Enter)]
    );
}

/// AC3: keystrokes removed with BackSpace in the preedit are not in the pieces.
#[test]
fn removed_keystrokes_are_not_logged() {
    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.raw("kyouz\u{8}ha");
    assert!(!r.key(Key::Enter));
    assert_eq!(r.text(), "きょうは");
    let events = r.take();
    let keys: String = flushes(&events).iter().map(|p| p.keys.as_str()).collect();
    assert_eq!(keys, "kyouha");
    assert!(!events.contains(&LogEvent::PassBackspace));
}

/// AC2: the flush of every place carries its trigger; the joined surfaces equal the
/// flushed text (checked at every step by `Rec`).
#[test]
fn triggers_of_every_flush() {
    // The keystroke after a period: up to the period.
    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.typ("kyou.h");
    assert_eq!(r.text(), "きょう。");
    let ev = r.take();
    assert!(!ev.is_empty());
    assert!(flushes(&ev).iter().all(|p| p.trigger == FlushTrigger::Period), "{ev:?}");
    assert_eq!(flushes(&ev).iter().map(|p| p.keys.as_str()).collect::<String>(), "kyou.");

    // Punctuation with no preceding segment, on the keystroke: 「！」 with the text
    // before it (after the period-like 「！」), then 「？」 at once.
    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.typ("kyou!?");
    assert_eq!(r.text(), "きょう！？");
    let ev = r.take();
    let f = flushes(&ev);
    assert_eq!(f.last().unwrap().surface, "？");
    assert_eq!(f.last().unwrap().trigger, FlushTrigger::Punct);
    assert_eq!(f.last().unwrap().keys, "?");
    assert!(f[..f.len() - 1].iter().all(|p| p.trigger == FlushTrigger::Period), "{ev:?}");

    // A comma alone at the start flushes at once.
    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.raw(",");
    assert_eq!(r.text(), "、");
    assert_eq!(r.take(), [piece("、", "、", ",", false, FlushTrigger::Punct)]);

    // Enter.
    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.typ("kyou");
    assert!(!r.key(Key::Enter));
    let ev = r.take();
    // Held one character each: き|ょ is not a clean keystroke cut (`kyo`), ょ|う is.
    assert_eq!(
        ev,
        [
            piece("きょ", "きょ", "kyo", false, FlushTrigger::Enter),
            piece("う", "う", "u", false, FlushTrigger::Enter),
            LogEvent::Boundary(BoundaryCause::Enter),
        ]
    );
    assert_eq!(r.text(), "きょう");

    // The moving keys and Escape.
    for k in [Key::Left, Key::Right, Key::Up, Key::Down, Key::Move, Key::Escape] {
        let mut r = Rec::new(machine(), Mock::new(&[]));
        r.raw("kyou");
        assert!(!r.key(k));
        let want = [piece("きょう", "きょう", "kyou", false, FlushTrigger::Move), LogEvent::Boundary(BoundaryCause::Move)];
        assert_eq!(r.take(), want, "{k:?}");
    }

    // commit_all and reset.
    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.raw("kyou");
    r.commit_all();
    let commit = LogEvent::Boundary(BoundaryCause::CommitAll);
    assert_eq!(r.take(), [piece("きょう", "きょう", "kyou", false, FlushTrigger::CommitAll), commit.clone()]);
    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.raw("kan");
    r.m.reset();
    r.drain();
    assert_eq!(r.take(), [piece("かん", "かん", "kan", false, FlushTrigger::CommitAll), commit]);

    // Ctrl+K in normal input.
    let mut r = Rec::new(machine(), Mock::new(&[("きょう", "今日", UNSURE)]));
    r.typ("kyouha");
    assert!(r.key(Key::Approve));
    assert_eq!(r.text(), "今日");
    assert_eq!(r.take(), [piece("今日", "きょう", "kyou", false, FlushTrigger::Approve)]);

    // The preedit limit.
    let mut r = Rec::new(machine(), Mock::new(&[]));
    for _ in 0..1400 {
        r.raw("ka");
    }
    assert!(r.m.preedit().text.len() <= PREEDIT_MAX_BYTES);
    let ev = r.take();
    assert!(!ev.is_empty());
    assert!(flushes(&ev).iter().all(|p| p.trigger == FlushTrigger::Limit && p.keys == "ka"), "limit");
    r.commit_all();
    assert_eq!(r.text(), "か".repeat(1400));
}

/// AC2: candidate mode: Ctrl+K, Down, a character and Space flush the selected
/// candidate with `Candidate`; Enter flushes everything with `Enter` and one boundary.
#[test]
fn triggers_in_candidate_mode() {
    let words = || Mock::new(&[("かき", "柿", SURE), ("を", "を", SURE), ("たべた", "食べた", SURE)]);
    for k in [Key::Approve, Key::Down, Key::Char('a'), Key::Space] {
        let mut r = Rec::new(machine(), words());
        r.typ("kakiwotabeta");
        assert!(r.key(Key::Convert));
        assert!(r.key(k));
        let ev = r.take();
        assert_eq!(ev[0], piece("柿", "かき", "kaki", false, FlushTrigger::Candidate), "{k:?}");
        assert_eq!(r.text(), "柿", "{k:?}");
        assert_eq!(boundaries(&ev), 0, "{k:?}");
    }

    let mut r = Rec::new(machine(), words());
    r.typ("kakiwotabeta");
    assert!(r.key(Key::Convert));
    assert!(!r.key(Key::Enter));
    assert_eq!(r.text(), "柿を食べた");
    let ev = r.take();
    assert_eq!(ev[0], piece("柿", "かき", "kaki", false, FlushTrigger::Enter));
    assert_eq!(ev.last(), Some(&LogEvent::Boundary(BoundaryCause::Enter)));
    assert_eq!(boundaries(&ev), 1);
    assert!(flushes(&ev).iter().all(|p| p.trigger == FlushTrigger::Enter));
}

/// SC1, E5: Enter, the moving keys, Escape, commit_all and reset with an empty preedit
/// each give exactly one boundary and nothing else; with a preedit, one boundary after
/// the flush.
#[test]
fn boundaries_with_an_empty_preedit() {
    for (k, cause) in [
        (Key::Enter, BoundaryCause::Enter),
        (Key::Left, BoundaryCause::Move),
        (Key::Right, BoundaryCause::Move),
        (Key::Up, BoundaryCause::Move),
        (Key::Down, BoundaryCause::Move),
        (Key::Move, BoundaryCause::Move),
        (Key::Escape, BoundaryCause::Move),
    ] {
        let mut m = machine();
        assert!(!m.handle(k));
        assert_eq!(m.take_log_events(), [LogEvent::Boundary(cause)], "{k:?}");
    }
    let mut m = machine();
    m.commit_all();
    assert_eq!(m.take_log_events(), [LogEvent::Boundary(BoundaryCause::CommitAll)]);
    m.reset();
    assert_eq!(m.take_log_events(), [LogEvent::Boundary(BoundaryCause::CommitAll)]);

    for k in [Key::Enter, Key::Left, Key::Escape, Key::Move] {
        let mut r = Rec::new(machine(), Mock::new(&[("きょう", "今日", SURE)]));
        r.typ("kyouha");
        assert!(!r.key(k));
        let ev = r.take();
        assert_eq!(boundaries(&ev), 1, "{k:?}");
        assert!(matches!(ev.last(), Some(LogEvent::Boundary(_))), "{k:?}");
        assert!(ev.len() > 1, "{k:?}");
    }
}

/// AC2: taking the events or not changes nothing: the same flushed text, preedit and
/// left context of the next ticket, and the same events in the end.
#[test]
fn taking_events_changes_nothing() {
    let words = || Mock::new(&[("きょう", "今日", SURE), ("は", "は", SURE), ("ねこ", "猫", SURE), ("が", "が", SURE)]);
    let script: Vec<Key> = "kyouhanekoga\n"
        .chars()
        .map(key_of)
        .chain([Key::Left])
        .chain("nekoga".chars().map(key_of))
        .chain([Key::Convert, Key::Convert, Key::Approve])
        .chain("kyou".chars().map(key_of))
        .collect();
    let mut a = machine();
    let mut ja = words();
    let mut b = machine();
    let mut jb = words();
    let mut taken = Vec::new();
    for k in script {
        assert_eq!(a.handle(k), b.handle(k));
        settle(&mut a, &mut ja);
        settle(&mut b, &mut jb);
        taken.extend(b.take_log_events());
        assert_eq!(a.take_commit(), b.take_commit());
        assert_eq!(a.preedit(), b.preedit());
        assert_eq!(a.mode(), b.mode());
        let (ta, tb) = (a.judge_ticket(), b.judge_ticket());
        assert_eq!(ta.map(|t| t.left_context), tb.map(|t| t.left_context));
    }
    assert_eq!(ja.requests, jb.requests);
    assert_eq!(a.take_log_events(), taken);
}

/// AC4: an English word and Space after Japanese: the Japanese piece, then the English
/// piece with its space.
#[test]
fn english_word_and_space() {
    let mut r = Rec::new(machine_with(config(Punct::Attach, 1, 10)), Mock::new(&[("きょうは", "今日は", SURE)]));
    r.typ("kyouhatest");
    assert!(r.key(Key::Space));
    assert_eq!(r.text(), "今日はtest ");
    assert_eq!(
        r.take(),
        [
            piece("今日は", "きょうは", "kyouha", false, FlushTrigger::EnglishSpace),
            piece("test ", "test", "test", true, FlushTrigger::EnglishSpace),
        ]
    );

    // Typed after a full-width space.
    let mut r = Rec::new(machine(), Mock::new(&[("きょうは", "今日は", SURE)]));
    r.typ("kyouha test ");
    assert_eq!(r.text(), format!("今日は{SPACE}test "));
    let ev = r.take();
    let f = flushes(&ev);
    assert_eq!(*f.last().unwrap(), &FlushPiece {
        surface: "test ".into(),
        reading: "test".into(),
        keys: "test".into(),
        english: true,
        trigger: FlushTrigger::EnglishSpace
    });
    assert!(f[..f.len() - 1].iter().all(|p| !p.english && p.trigger == FlushTrigger::EnglishSpace), "{ev:?}");

    // The case as typed.
    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.typ("KeyBoard ");
    assert_eq!(r.take(), [piece("KeyBoard ", "KeyBoard", "KeyBoard", true, FlushTrigger::EnglishSpace)]);
}

/// AC4: an English word before a period or Enter is one English piece without a space.
#[test]
fn english_word_before_period_and_enter() {
    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.raw("KeyBoard.");
    assert!(!r.key(Key::Enter));
    assert_eq!(r.text(), "KeyBoard。");
    let ev = r.take();
    assert_eq!(
        ev,
        [
            piece("KeyBoard", "KeyBoard", "KeyBoard", true, FlushTrigger::Enter),
            piece("。", "。", ".", false, FlushTrigger::Enter),
            LogEvent::Boundary(BoundaryCause::Enter),
        ]
    );

    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.typ("kyouhaTest.k");
    assert_eq!(r.text(), "きょうはTest。");
    let ev = r.take();
    let f = flushes(&ev);
    let english: Vec<_> = f.iter().filter(|p| p.english).collect();
    assert_eq!(english.len(), 1);
    assert_eq!(english[0].surface, "Test");
    assert_eq!(english[0].keys, "Test");
    assert_eq!(f.last().unwrap().surface, "。");
    assert!(f.iter().all(|p| p.trigger == FlushTrigger::Period));

    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.raw("kyouhatest");
    assert!(!r.key(Key::Enter));
    assert_eq!(r.text(), "きょうはtest");
    assert_eq!(
        r.take(),
        [
            piece("きょうは", "きょうは", "kyouha", false, FlushTrigger::Enter),
            piece("test", "test", "test", true, FlushTrigger::Enter),
            LogEvent::Boundary(BoundaryCause::Enter),
        ]
    );
}

/// AC4, AC5: the English spelling chosen in candidate mode is one English piece, its
/// space included, after a `Reselect` with `english` set.
#[test]
fn english_spelling_in_candidate_mode() {
    let mut r = Rec::new(machine(), Mock::new(&[("まで", "迄", UNSURE)]));
    r.typ("made ");
    assert!(r.key(Key::Convert));
    assert!(r.m.select_candidate(1));
    assert!(r.key(Key::Approve));
    assert_eq!(r.text(), "made ");
    let ev = r.take();
    assert_eq!(ev[0], LogEvent::Reselect { before: "迄".into(), after: "made".into(), english: true });
    match &ev[1] {
        LogEvent::Flush(p) => {
            assert_eq!((p.surface.as_str(), p.reading.as_str(), p.english), ("made ", "made", true));
            assert_eq!(p.trigger, FlushTrigger::Candidate);
            assert!(p.keys.starts_with("made"), "{p:?}");
        }
        e => panic!("{e:?}"),
    }
}

/// AC4: a word readable both ways that flushes as its spelling is one English piece
/// with its space.
#[test]
fn both_word_flushed_as_spelling() {
    let mut j = Mock::new(&[("まで", "迄", UNSURE), ("です", "です", SURE)]);
    j.spell_first = vec!["made".to_string()];
    j.spell_margin = Some(SURE);
    let mut r = Rec::new(held1(), j);
    r.typ("made desu");
    assert!(r.out.starts_with("made "), "{}", r.out);
    let ev = r.take();
    let f = flushes(&ev);
    assert_eq!((f[0].surface.as_str(), f[0].reading.as_str(), f[0].english), ("made ", "made", true));
    assert_eq!(f[0].trigger, FlushTrigger::Judgment);
    assert!(f[0].keys.starts_with("made"), "{:?}", f[0]);
}

/// AC5: Ctrl+J, Ctrl+J, Ctrl+K: one `Reselect` right before the `Flush`; item 0 gives
/// none.
#[test]
fn reselect_before_the_flush() {
    let words = || {
        Mock::new(&[("かき", "柿", SURE), ("を", "を", SURE), ("たべた", "食べた", SURE)]).with_alts(&[("かき", "牡蠣")])
    };
    let mut r = Rec::new(machine(), words());
    r.typ("kakiwotabeta");
    assert!(r.key(Key::Convert));
    assert!(r.key(Key::Convert));
    assert!(r.key(Key::Approve));
    assert_eq!(r.text(), "牡蠣");
    assert_eq!(
        r.take(),
        [
            LogEvent::Reselect { before: "柿".into(), after: "牡蠣".into(), english: false },
            piece("牡蠣", "かき", "kaki", false, FlushTrigger::Candidate),
        ]
    );

    let mut r = Rec::new(machine(), words());
    r.typ("kakiwotabeta");
    assert!(r.key(Key::Convert));
    assert!(r.key(Key::Approve));
    let ev = r.take();
    assert_eq!(ev, [piece("柿", "かき", "kaki", false, FlushTrigger::Candidate)]);

    // Enter in candidate mode with another candidate: Reselect, then the flush.
    let mut r = Rec::new(machine(), words());
    r.typ("kakiwotabeta");
    assert!(r.key(Key::Convert));
    assert!(r.key(Key::Convert));
    assert!(!r.key(Key::Enter));
    let ev = r.take();
    assert!(matches!(&ev[0], LogEvent::Reselect { after, .. } if after == "牡蠣"));
    assert_eq!(ev[1], piece("牡蠣", "かき", "kaki", false, FlushTrigger::Enter));
}

/// AC6: edit mode: entering, Enter (no boundary), Escape, commit_all while editing.
#[test]
fn edit_mode_events() {
    let words = || Mock::new(&[("ねこ", "猫", SURE), ("が", "が", SURE), ("いる", "居る", SURE)]);
    let mut r = Rec::new(edit_machine(), words());
    r.typ("nekogairu");
    assert!(r.key(Key::Convert));
    assert!(r.key(Key::Backspace));
    assert_eq!(r.m.mode(), Mode::Edit);
    assert_eq!(r.take(), [LogEvent::EditEnter]);
    assert!(r.key(Key::Enter));
    let ev = r.take();
    assert!(
        matches!(ev.as_slice(), [LogEvent::EditEnd { reading }] if !reading.is_empty() && "ねこがいる".starts_with(reading.as_str())),
        "{ev:?}"
    );
    r.settle();
    assert!(r.key(Key::Convert));
    assert!(r.key(Key::Backspace));
    assert!(r.key(Key::Char('u')));
    // Back to the candidate mode it was opened from, then to normal input.
    assert!(r.key(Key::Escape));
    assert_eq!(r.m.mode(), Mode::Candidate);
    assert!(r.key(Key::Escape));
    assert_eq!(r.m.mode(), Mode::Normal);
    assert_eq!(r.take(), [LogEvent::EditEnter, LogEvent::EditCancel]);
    assert!(r.key(Key::Convert));
    assert!(r.key(Key::Backspace));
    r.commit_all();
    let ev = r.take();
    assert_eq!(ev[0], LogEvent::EditEnter);
    // Ended by the flush: the range went out as kana, no reading.
    assert_eq!(ev[1], LogEvent::EditEnd { reading: String::new() });
    assert!(matches!(ev[2], LogEvent::Flush(_)));
    assert_eq!(ev.last(), Some(&LogEvent::Boundary(BoundaryCause::CommitAll)));
    assert_eq!(boundaries(&ev), 1);
    assert_eq!(r.text(), "ねこが居る");

    // Left past the start of the preedit in edit mode: a moving key.
    let mut r = Rec::new(edit_machine(), words());
    r.typ("nekogairu");
    assert!(r.key(Key::Convert));
    assert!(r.key(Key::Backspace));
    let mut passed = false;
    for _ in 0..64 {
        if !r.key(Key::Left) {
            passed = true;
            break;
        }
    }
    assert!(passed);
    let ev = r.take();
    assert_eq!(ev[0], LogEvent::EditEnter);
    assert_eq!(ev.last(), Some(&LogEvent::Boundary(BoundaryCause::Move)));
    assert_eq!(boundaries(&ev), 1);
    assert!(flushes(&ev).iter().all(|p| p.trigger == FlushTrigger::Move));
    // The edited head flushes as kana, the segments after it as they were judged.
    assert_eq!(r.text(), "ねこが居る");
}

/// AC7, E19: BackSpace with an empty preedit: one `PassBackspace` each, nothing else,
/// no content. With a preedit, none.
#[test]
fn pass_backspace_counts_only() {
    let mut m = machine();
    assert!(!m.handle(Key::Backspace));
    assert!(!m.handle(Key::Backspace));
    assert_eq!(m.take_log_events(), [LogEvent::PassBackspace, LogEvent::PassBackspace]);
    assert_eq!(m.take_commit(), "");

    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.raw("ka");
    // One sound: か goes with one BackSpace.
    assert!(r.key(Key::Backspace));
    assert!(r.take().is_empty());
    assert!(!r.m.is_active());
    assert!(!r.key(Key::Backspace));
    assert_eq!(r.take(), [LogEvent::PassBackspace]);

    // After a flush the preedit is empty again: BackSpace goes to the application.
    let mut r = Rec::new(machine(), Mock::new(&[]));
    r.raw("test ");
    r.take();
    assert_eq!(r.text(), "test ");
    assert!(!r.key(Key::Backspace));
    assert_eq!(r.take(), [LogEvent::PassBackspace]);
}
