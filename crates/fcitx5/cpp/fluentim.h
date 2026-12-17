// C ABI of the fluentim-fcitx5 static library (see ../src/lib.rs).
#pragma once

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct FluentimContext FluentimContext;
typedef void (*FluentimNotifyFn)(void *user);

enum {
    FLUENTIM_MOD_SHIFT = 1,
    FLUENTIM_MOD_CTRL = 2,
    FLUENTIM_MOD_ALT = 4,
};

enum {
    FLUENTIM_RESULT_CONSUMED = 1,
    FLUENTIM_RESULT_MODE_CHANGED = 2,
};

enum {
    FLUENTIM_SPAN_INPUT = 0,
    FLUENTIM_SPAN_CONVERTED = 1,
    FLUENTIM_SPAN_FOCUSED = 2,
};

bool fluentim_init(void);
FluentimContext *fluentim_context_new(void);
void fluentim_context_free(FluentimContext *ctx);
void fluentim_context_set_notify(FluentimContext *ctx, FluentimNotifyFn fn, void *user);

uint32_t fluentim_process_key(FluentimContext *ctx, uint32_t sym, uint32_t unicode, uint32_t mods);
bool fluentim_apply_live(FluentimContext *ctx);
bool fluentim_select_candidate(FluentimContext *ctx, uint32_t index);
void fluentim_commit_all(FluentimContext *ctx);
void fluentim_reset(FluentimContext *ctx);
bool fluentim_is_active(FluentimContext *ctx);
bool fluentim_is_open(FluentimContext *ctx);
void fluentim_set_open(FluentimContext *ctx, bool open);
void fluentim_set_left_context(FluentimContext *ctx, const char *text);

// Input log: the context's application name (empty when unknown),
// frontend name and capability flags, sent on creation, activation, before
// every key event and when the capabilities change; and focus out / reset,
// called with or without a preedit (true: something was committed).
void fluentim_context_set_info(FluentimContext *ctx, const char *program, const char *frontend, uint64_t capabilities);
bool fluentim_focus_out(FluentimContext *ctx);
bool fluentim_click(FluentimContext *ctx);

const char *fluentim_commit_text(FluentimContext *ctx);
const char *fluentim_preedit_text(FluentimContext *ctx);
uint32_t fluentim_preedit_caret(FluentimContext *ctx);
uint32_t fluentim_preedit_span_count(FluentimContext *ctx);
void fluentim_preedit_span(FluentimContext *ctx, uint32_t i, uint32_t *start, uint32_t *end, uint32_t *attr);

// Candidate mode: every candidate (absolute indexes), the selected one (-1:
// no list) and the selected candidate's range for setAuxDown.
uint32_t fluentim_candidate_count(FluentimContext *ctx);
const char *fluentim_candidate(FluentimContext *ctx, uint32_t i);
int32_t fluentim_candidate_cursor(FluentimContext *ctx);
const char *fluentim_candidate_aux(FluentimContext *ctx);

#ifdef __cplusplus
}
#endif
