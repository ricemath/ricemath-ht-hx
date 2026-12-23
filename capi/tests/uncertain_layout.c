/* C99 layout and note-text test of ricemath_ht_hx_uncertain.h. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_ht_hx_uncertain.h"

static int failures;

static void check(int ok, const char *what)
{
    failures += ok ? 0 : 1;
    (void)printf("%s: %s\n", ok ? "ok" : "FAIL", what);
}

static int has(const char *text, const char *part)
{
    return strstr(text, part) != NULL;
}

static void layouts(void)
{
    check(sizeof(rm_measured) == 16, "rm_measured size");
    check(offsetof(rm_measured, std_dev) == 8, "rm_measured std_dev offset");
    check(sizeof(rm_measured_out) == 24, "rm_measured_out size");
    check(offsetof(rm_measured_out, note) == 16, "rm_measured_out note offset");
    check(sizeof(rm_measured_f32) == 8, "rm_measured_f32 size");
    check(offsetof(rm_measured_f32, std_dev) == 4, "rm_measured_f32 std_dev offset");
    check(sizeof(rm_measured_out_f32) == 12, "rm_measured_out_f32 size");
    check(offsetof(rm_measured_out_f32, note) == 8, "rm_measured_out_f32 note offset");
    check(offsetof(rm_measured_out, value) == 0, "value first");
}

static void notes(void)
{
    check(has(rm_ht_hx_note_text(0), "no issue"), "note 0");
    check(has(rm_ht_hx_note_text(RM_HT_HX_NOTE_NEAR_LIMIT + 256 * 3), "near_limit: input position 2"), "near_limit position 2");
    check(has(rm_ht_hx_note_text(RM_HT_HX_NOTE_UNAVAILABLE + 256), "unavailable: input position 0"), "unavailable position 0");
    check(has(rm_ht_hx_note_text(1), "near_limit"), "near_limit without input");
    check(has(rm_ht_hx_note_text(2), "unavailable"), "unavailable without input");
    check(has(rm_ht_hx_note_text(3), "unknown"), "unknown kind");
    check(rm_hx_error_kind(RM_HX_UNKNOWN_ERROR) == 6, "plain error numbers kept");
}

int main(void)
{
    layouts();
    notes();
    return failures == 0 ? 0 : 1;
}
