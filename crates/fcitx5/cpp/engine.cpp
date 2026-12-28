// fluentim input method engine for fcitx5.
//
// A thin frontend: key events go to the Rust input machine (fluentim.h),
// and the resulting commit text and preedit are shown through fcitx5's input
// panel. Judgments come back from a worker thread through onLiveReady ->
// EventDispatcher::schedule -> applyLive -> fluentim_apply_live -> updateUI.
// The document's surrounding text is neither read nor rewritten.
//
// Input log: the context's application name, frontend name and
// capability flags go to Rust on creation, activation, before every key event
// and when the capabilities change (InputContextCapabilityChanged), and focus
// out / reset are reported even with an empty preedit. Rust decides whether
// anything is recorded; this file writes nothing.

#include <fcitx-config/configuration.h>
#include <fcitx-config/option.h>
#include <fcitx-utils/event.h>
#include <fcitx-utils/eventdispatcher.h>
#include <fcitx-utils/key.h>
#include <fcitx-utils/log.h>
#include <fcitx/addonfactory.h>
#include <fcitx/addoninstance.h>
#include <fcitx/addonmanager.h>
#include <fcitx/candidatelist.h>
#include <fcitx/event.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputcontextmanager.h>
#include <fcitx/inputcontextproperty.h>
#include <fcitx/inputmethodengine.h>
#include <fcitx/inputpanel.h>
#include <fcitx/instance.h>
#include <fcitx/text.h>
#include <fcitx/userinterface.h>

#include <ctime>
#include <memory>
#include <string>
#include <vector>

#include "fluentim.h"

namespace {

FCITX_DEFINE_LOG_CATEGORY(fluentim_log, "fluentim");
#define FLUENTIM_DEBUG() FCITX_LOGC(fluentim_log, Debug)
#define FLUENTIM_WARN() FCITX_LOGC(fluentim_log, Warn)

class FluentimEngine;

/// Sends the context's application, frontend and capability flags to Rust.
void sendInfo(FluentimContext *ctx, fcitx::InputContext &ic, fcitx::CapabilityFlags flags) {
    const std::string frontend(ic.frontendName());
    fluentim_context_set_info(ctx, ic.program().c_str(), frontend.c_str(), flags.toInteger());
}

void sendInfo(FluentimContext *ctx, fcitx::InputContext &ic) { sendInfo(ctx, ic, ic.capabilityFlags()); }

/// Before deactivate/reset. fcitx5 switches the input method away when a
/// field becomes a password or disabled field, on
/// InputContextCapabilityAboutToChange, before the context has the new flags
/// (Instance::shouldSwitchIM). That switch is recorded as not loggable (N3);
/// the next activation or key sends the real flags again.
void sendInfo(FluentimContext *ctx, fcitx::InputContext &ic, const fcitx::InputContextEvent &event) {
    if (event.type() == fcitx::EventType::InputContextSwitchInputMethod &&
        static_cast<const fcitx::InputContextSwitchInputMethodEvent &>(event).reason() ==
            fcitx::InputMethodSwitchedReason::CapabilityChanged) {
        sendInfo(ctx, ic, ic.capabilityFlags() | fcitx::CapabilityFlag::Disable);
    } else {
        sendInfo(ctx, ic);
    }
}

/// Identifies an input context for the judgment callback, which
/// runs on a worker thread and may outlive the context.
struct NotifyTarget {
    FluentimEngine *engine;
    fcitx::ICUUID uuid;
};

class FluentimState : public fcitx::InputContextProperty {
public:
    FluentimState(FluentimEngine *engine, fcitx::InputContext &ic);
    ~FluentimState() override { fluentim_context_free(ctx_); }
    FluentimState(const FluentimState &) = delete;
    FluentimState &operator=(const FluentimState &) = delete;

    FluentimContext *ctx() const { return ctx_; }

    /// Whether the last updateUI showed candidates.
    bool candidatesShown = false;
    /// Fires once after the first update of candidate mode (see reanchor).
    std::unique_ptr<fcitx::EventSourceTime> reanchorTimer;

private:
    FluentimContext *ctx_;
    NotifyTarget target_;
};

// fcitx5 keeps no settings of fluentim: they are in config.txt. The one entry
// here is a program, and the config tool starts it (found on PATH) instead of
// showing a dialog.
FCITX_CONFIGURATION(FluentimConfig,
                    fcitx::ExternalOption settings{this, "Settings", "設定アプリを開く", "fluentim-settings"};);

class FluentimEngine : public fcitx::InputMethodEngineV2 {
public:
    explicit FluentimEngine(fcitx::Instance *instance)
        : instance_(instance),
          factory_([this](fcitx::InputContext &ic) { return new FluentimState(this, ic); }) {
        if (!fluentim_init()) {
            FLUENTIM_WARN() << "the Mitsume bundle mitsume-v1-nano (the converter) not found or not opened; fluentim will pass keys through";
        }
        instance_->inputContextManager().registerProperty("fluentimState", &factory_);
        dispatcher_.attach(&instance_->eventLoop());
        // A field that changes its kind decides recording again.
        capabilityWatcher_ = instance_->watchEvent(
            fcitx::EventType::InputContextCapabilityChanged, fcitx::EventWatcherPhase::Default,
            [this](fcitx::Event &event) {
                auto &e = static_cast<fcitx::CapabilityChangedEvent &>(event);
                auto *ic = e.inputContext();
                if (!ic || instance_->inputMethodEngine(ic) != this) {
                    return;
                }
                sendInfo(state(ic)->ctx(), *ic, e.newFlags());
            });
        // The context's info as soon as it is created.
        createdWatcher_ = instance_->watchEvent(
            fcitx::EventType::InputContextCreated, fcitx::EventWatcherPhase::Default, [this](fcitx::Event &event) {
                auto *ic = static_cast<fcitx::InputContextEvent &>(event).inputContext();
                if (ic) {
                    sendInfo(state(ic)->ctx(), *ic);
                }
            });
    }

    ~FluentimEngine() override { dispatcher_.detach(); }

    const fcitx::Configuration *getConfig() const override { return &config_; }

    void keyEvent(const fcitx::InputMethodEntry &, fcitx::KeyEvent &event) override {
        if (event.isRelease()) {
            return;
        }
        auto *ic = event.inputContext();
        auto *ctx = state(ic)->ctx();
        sendInfo(ctx, *ic);
        const fcitx::Key key = event.rawKey();
        const auto states = key.states();
        if (states.test(fcitx::KeyState::Super)) {
            return;
        }
        uint32_t mods = 0;
        if (states.test(fcitx::KeyState::Shift)) {
            mods |= FLUENTIM_MOD_SHIFT;
        }
        if (states.test(fcitx::KeyState::Ctrl)) {
            mods |= FLUENTIM_MOD_CTRL;
        }
        if (states.test(fcitx::KeyState::Alt)) {
            mods |= FLUENTIM_MOD_ALT;
        }
        const uint32_t sym = static_cast<uint32_t>(key.sym());
        const uint32_t unicode = fcitx::Key::keySymToUnicode(key.sym());
        const uint32_t r = fluentim_process_key(ctx, sym, unicode, mods);
        if (!(r & FLUENTIM_RESULT_CONSUMED)) {
            // The key goes to the application; anything flushed by it (Enter
            // with a preedit) is committed first.
            if (fluentim_commit_text(ctx)[0] != '\0') {
                updateUI(ic, ctx);
            }
            return;
        }
        event.filterAndAccept();
        updateUI(ic, ctx);
        if (r & FLUENTIM_RESULT_MODE_CHANGED) {
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
            instance_->showInputMethodInformation(ic);
        }
    }

    void activate(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) override {
        auto *ic = event.inputContext();
        sendInfo(state(ic)->ctx(), *ic);
        ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
    }

    void deactivate(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) override {
        // Focus moved away or another input method was chosen: keep the
        // text, as Windows does. Without a preedit only the boundary is
        // recorded; nothing is committed. The flags are sent
        // first: a switch caused by a new kind of field is decided with them.
        auto *ic = event.inputContext();
        auto *ctx = state(ic)->ctx();
        sendInfo(ctx, *ic, event);
        if (fluentim_focus_out(ctx)) {
            updateUI(ic, ctx);
        }
    }

    void reset(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) override {
        auto *ic = event.inputContext();
        auto *ctx = state(ic)->ctx();
        sendInfo(ctx, *ic, event);
        if (fluentim_click(ctx)) {
            updateUI(ic, ctx);
        }
    }

    std::string subModeLabelImpl(const fcitx::InputMethodEntry &, fcitx::InputContext &ic) override {
        return fluentim_is_open(state(&ic)->ctx()) ? "あ" : "A";
    }

    // The tray shows this icon rather than the label (the label only with
    // "Prefer Text Icon"), so each mode has its own (docs/logo).
    std::string subModeIconImpl(const fcitx::InputMethodEntry &, fcitx::InputContext &ic) override {
        return fluentim_is_open(state(&ic)->ctx()) ? "fluentim-hiragana" : "fluentim-alpha";
    }

    /// A candidate was clicked (absolute index).
    void selectCandidate(fcitx::InputContext *ic, uint32_t index) {
        auto *ctx = state(ic)->ctx();
        if (fluentim_select_candidate(ctx, index)) {
            updateUI(ic, ctx);
        }
    }

    /// Worker thread: a judgment is ready.
    static void onLiveReady(void *user) {
        auto target = *static_cast<NotifyTarget *>(user);
        target.engine->dispatcher_.schedule([target]() { target.engine->applyLive(target.uuid); });
    }

private:
    FluentimState *state(fcitx::InputContext *ic) { return ic->propertyFor(&factory_); }

    void applyLive(const fcitx::ICUUID &uuid) {
        auto *ic = instance_->inputContextManager().findByUUID(uuid);
        if (!ic || instance_->inputMethodEngine(ic) != this) {
            return;
        }
        auto *ctx = state(ic)->ctx();
        if (fluentim_apply_live(ctx)) {
            updateUI(ic, ctx);
        }
    }

    void updateUI(fcitx::InputContext *ic, FluentimContext *ctx);
    void scheduleReanchor(fcitx::InputContext *ic);
    void reanchor(fcitx::InputContext *ic);

    FluentimConfig config_;
    fcitx::Instance *instance_;
    fcitx::FactoryFor<FluentimState> factory_;
    fcitx::EventDispatcher dispatcher_;
    std::unique_ptr<fcitx::HandlerTableEntry<fcitx::EventHandler>> capabilityWatcher_;
    std::unique_ptr<fcitx::HandlerTableEntry<fcitx::EventHandler>> createdWatcher_;
};

FluentimState::FluentimState(FluentimEngine *engine, fcitx::InputContext &ic)
    : ctx_(fluentim_context_new()), target_{engine, ic.uuid()} {
    fluentim_context_set_notify(ctx_, &FluentimEngine::onLiveReady, &target_);
    // The info is sent by the InputContextCreated watcher: the property is built
    // inside InputContext's constructor, where frontendName() cannot be called.
}

class FluentimCandidateWord : public fcitx::CandidateWord {
public:
    FluentimCandidateWord(FluentimEngine *engine, const char *text, uint32_t index)
        : fcitx::CandidateWord(fcitx::Text(text)), engine_(engine), index_(index) {}

    void select(fcitx::InputContext *ic) const override { engine_->selectCandidate(ic, index_); }

private:
    FluentimEngine *engine_;
    uint32_t index_;
};

void FluentimEngine::updateUI(fcitx::InputContext *ic, FluentimContext *ctx) {
    const std::string commit = fluentim_commit_text(ctx);
    if (!commit.empty()) {
        ic->commitString(commit);
    }
    auto &panel = ic->inputPanel();
    panel.reset();

    const std::string pre = fluentim_preedit_text(ctx);
    fcitx::Text text;
    const uint32_t spans = fluentim_preedit_span_count(ctx);
    for (uint32_t i = 0; i < spans; ++i) {
        uint32_t start = 0, end = 0, attr = 0;
        fluentim_preedit_span(ctx, i, &start, &end, &attr);
        if (start > end || end > pre.size()) {
            continue;
        }
        // Every span is underlined; the state is shown by the characters
        // (decided: kanji and kana, held: hiragana), never by marks. The
        // target of candidate mode and the segment being edited in edit mode
        // are also highlighted.
        // DontCommit: on focus out fcitx5 must not commit the shown preedit
        // itself; deactivate() flushes it through the machine (unresolved
        // romaji resolves by the last rule, nothing twice).
        fcitx::TextFormatFlags fmt = fcitx::TextFormatFlag::Underline;
        fmt |= fcitx::TextFormatFlag::DontCommit;
        if (attr == FLUENTIM_SPAN_FOCUSED) {
            fmt |= fcitx::TextFormatFlag::HighLight;
        }
        text.append(pre.substr(start, end - start), fmt);
    }
    text.setCursor(static_cast<int>(fluentim_preedit_caret(ctx)));
    if (ic->capabilityFlags().test(fcitx::CapabilityFlag::Preedit)) {
        panel.setClientPreedit(text);
    } else {
        panel.setPreedit(text);
    }

    // Candidate mode: fcitx5's own candidate window (no window of fluentim's), vertical, without
    // labels (digits are typed as text). The page holding the selected candidate is shown, so
    // the selection is always visible. The range goes to the aux line as is.
    const uint32_t n = fluentim_candidate_count(ctx);
    const int cursor = fluentim_candidate_cursor(ctx);
    const bool shown = n > 0 && cursor >= 0 && cursor < static_cast<int>(n);
    // The first update of candidate mode: entering it (Ctrl+J or Henkan in
    // normal input or edit mode), or the next segment after the head was
    // committed (Ctrl+K, Down).
    auto *st = state(ic);
    const bool first = shown && (!st->candidatesShown || !commit.empty());
    st->candidatesShown = shown;
    if (shown) {
        constexpr int kPageSize = 9;
        auto list = std::make_unique<fcitx::CommonCandidateList>();
        list->setLayoutHint(fcitx::CandidateLayoutHint::Vertical);
        list->setPageSize(kPageSize);
        list->setLabels(std::vector<std::string>(kPageSize, ""));
        for (uint32_t i = 0; i < n; ++i) {
            list->append<FluentimCandidateWord>(this, fluentim_candidate(ctx, i), i);
        }
        list->setGlobalCursorIndex(cursor);
        list->setPage(cursor / kPageSize);
        panel.setCandidateList(std::move(list));
        panel.setAuxDown(fcitx::Text(fluentim_candidate_aux(ctx)));
    }
    ic->updatePreedit();
    ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
    if (first && ic->capabilityFlags().test(fcitx::CapabilityFlag::Preedit)) {
        scheduleReanchor(ic);
    }
}

// fcitx5's candidate window goes under the highlighted
// head only if the application reports the caret at the head. A
// text-input-v3 client of GTK (gtkimcontextwayland.c of GTK 4.22 and 3.24)
// sends its cursor rectangle only on a `done` whose preedit text differs from
// the one shown, and the rectangle it sends is the one computed for the
// preedit laid out before (set_cursor_location only stores it, after an idle
// relayout). So the first update of candidate mode reports the caret of
// normal input, at the end of the preedit before Ctrl+J, and the compositor
// keeps the window there until the next change of the preedit text. Once the
// client has laid out the caret at the head, the shown preedit is sent once
// empty and once again as it is: the empty one is a change of text, so the
// client sends the rectangle of the caret at the head. The text, the caret,
// the formats and the candidates stay those of the state.
constexpr uint64_t kReanchorDelayUsec = 100 * 1000;

void FluentimEngine::scheduleReanchor(fcitx::InputContext *ic) {
    auto *st = state(ic);
    const uint64_t when = fcitx::now(CLOCK_MONOTONIC) + kReanchorDelayUsec;
    if (st->reanchorTimer) {
        st->reanchorTimer->setTime(when);
        st->reanchorTimer->setOneShot();
        return;
    }
    // The timer belongs to the context's state, so it never outlives ic.
    st->reanchorTimer = instance_->eventLoop().addTimeEvent(
        CLOCK_MONOTONIC, when, 0, [this, ic](fcitx::EventSourceTime *, uint64_t) {
            reanchor(ic);
            return true;
        });
}

void FluentimEngine::reanchor(fcitx::InputContext *ic) {
    auto *ctx = state(ic)->ctx();
    const int cursor = fluentim_candidate_cursor(ctx);
    if (!ic->hasFocus() || instance_->inputMethodEngine(ic) != this ||
        !ic->capabilityFlags().test(fcitx::CapabilityFlag::Preedit) || cursor < 0 ||
        static_cast<uint32_t>(cursor) >= fluentim_candidate_count(ctx)) {
        return;
    }
    auto &panel = ic->inputPanel();
    const fcitx::Text shown = panel.clientPreedit();
    if (shown.empty()) {
        return;
    }
    panel.setClientPreedit(fcitx::Text());
    ic->updatePreedit();
    panel.setClientPreedit(shown);
    ic->updatePreedit();
    ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
}

class FluentimEngineFactory : public fcitx::AddonFactory {
public:
    fcitx::AddonInstance *create(fcitx::AddonManager *manager) override {
        return new FluentimEngine(manager->instance());
    }
};

} // namespace

FCITX_ADDON_FACTORY(FluentimEngineFactory);
