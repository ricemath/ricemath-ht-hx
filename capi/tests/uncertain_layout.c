/* C99 layout and note-text test of ricemath_ht_hx_uncertain.h. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_ht_hx_uncertain.h"

static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)

int main(void)
{
    rm_measured a = {1.0, 2.0};
    rm_measured_out b = {3.0, 4.0, 5};
    rm_measured_f32 c = {1.0f, 2.0f};
    rm_measured_out_f32 d = {3.0f, 4.0f, 5};
    const char *t;
    CHECK(sizeof a == 16 && offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof b == 24 && offsetof(rm_measured_out, std_dev) == 8 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof c == 8 && offsetof(rm_measured_f32, value) == 0 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof d == 12 && offsetof(rm_measured_out_f32, std_dev) == 4 && offsetof(rm_measured_out_f32, note) == 8);
    CHECK(sizeof b.note == 4 && sizeof a.value == 8 && sizeof c.value == 4);
    CHECK(d.note == 5 && b.note == 5);
    CHECK(strstr(rm_ht_hx_note_text(0), "no issue") != NULL);
    t = rm_ht_hx_note_text(RM_HT_HX_NOTE_NEAR_LIMIT + 256 * 3);
    CHECK(strstr(t, "near_limit") != NULL && strstr(t, "position 2") != NULL);
    t = rm_ht_hx_note_text(RM_HT_HX_NOTE_UNAVAILABLE + 256 * 1);
    CHECK(strstr(t, "unavailable") != NULL && strstr(t, "position 0") != NULL);
    CHECK(strstr(rm_ht_hx_note_text(1), "near_limit") != NULL);
    CHECK(strstr(rm_ht_hx_note_text(2), "unavailable") != NULL);
    CHECK(rm_ht_hx_note_text(7) == rm_ht_hx_note_text(7));
    CHECK(rm_hx_error_kind(RM_HX_UNKNOWN_ERROR) == 6);
    if (failures == 0) { printf("uncertain layout ok\n"); }
    return failures == 0 ? 0 : 1;
}
