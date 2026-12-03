# Copyright (c) 2026 Kevin J. Rice
"""Print the same calculations and error details as the C example."""

import sys

import ricemath_ht_hx as hx

effectiveness = hx.counterflow_effectiveness(2.0, 0.5)
sys.stdout.write(f"counterflow effectiveness: {effectiveness:.15g}\n")
sys.stdout.write(f"counterflow NTU: {hx.counterflow_ntu(effectiveness, 0.5):.15g}\n")
sys.stdout.write(f"shell tube effectiveness: {hx.shell_tube_effectiveness(2.0, 0.5, 2):.15g}\n")
sys.stdout.write(
    f"crossflow unmixed effectiveness: {hx.crossflow_unmixed_effectiveness(2.0, 0.5):.15g}\n"
)
sys.stdout.write(f"counterflow LMTD: {hx.counterflow_lmtd(100.0, 80.0, 20.0, 40.0):.15g}\n")
sys.stdout.write(
    f"shell tube correction factor: {hx.shell_tube_correction_factor(0.3, 1.5, 1):.15g}\n"
)
rating = hx.rate(hx.Arrangement.CROSSFLOW_UNMIXED, 100.0, 20.0, 2.0, 3.0, 4.0, 0)
sys.stdout.write(f"rating: {rating.duty:.15g} {rating.t_hot_out:.15g} {rating.t_cold_out:.15g}\n")
sys.stdout.write(
    f"counterflow effectiveness f32: {hx.counterflow_effectiveness_f32(2.0, 0.5):.6g}\n"
)
try:
    hx.counterflow_effectiveness(-1.0, 0.5)
except hx.InvalidInputError as error:
    sys.stdout.write(
        f"error: code={error.status} kind={error.kind} name={error.kind_name} "
        f"position={error.position} field={error.name} reason={error.reason}\n"
    )
