// C++ inclusion in both orders.
#include "uncertain_other.h"
#include "ricemath_ht_hx_uncertain.h"
#include "uncertain_other.h"

int main()
{
    rm_measured_out o = {1.0, 0.5, 0};
    rm_measured_out_f32 of = {1.0f, 0.5f, 0};
    return (o.value == 1.0 && of.std_dev == 0.5f && rm_ht_hx_note_text(0) != nullptr) ? 0 : 1;
}
