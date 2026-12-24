/* Second header first, then the optional header. */
#include "uncertain_other.h"
#include "ricemath_ht_hx_uncertain.h"

int main(void)
{
    rm_measured_out o = {1.0, 0.5, 2};
    return (o.note == 2 && rm_ht_hx_note_text(o.note) != 0) ? 0 : 1;
}
