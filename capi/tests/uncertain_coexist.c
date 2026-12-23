/* Optional header first, then a second header with the same guarded types. */
#include "ricemath_ht_hx_uncertain.h"
#include "uncertain_other.h"
#include "uncertain_other.h"
#include "ricemath_ht_hx_uncertain.h"

int main(void)
{
    rm_measured_out o = {1.0, 0.5, 0};
    rm_measured_out_f32 of = {1.0f, 0.5f, 0};
    rm_measured m = {o.value, o.std_dev};
    rm_measured_f32 mf = {of.value, of.std_dev};
    return (m.value == 1.0 && mf.std_dev == 0.5f) ? 0 : 1;
}
