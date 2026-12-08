//! Tests aimed at mutants of `crossflow_mixed` (row HX-MUTANTS-8). The equivalent mutants are
//! listed in `docs/mutants/8-crossflow-unmixed-crossflow-mixed.md`; the other tests of this row
//! are in the `#[cfg(test)]` modules of `src/crossflow_unmixed.rs` and `src/shell_tube.rs`.
use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_effectiveness as both_mixed;

/// Below `ntu = 1/8` the Bernoulli series gives `h`. At an NTU whose reciprocal overflows,
/// `1 / (1 - exp(-ntu)) - 1 / ntu` is `inf - inf`, so only the series gives a value: the
/// effectiveness is finite, at least 0 and at most `ntu`.
#[test]
fn both_mixed_at_an_ntu_whose_reciprocal_overflows() {
    for ntu in [1e-309_f64, 4e-310, f64::from_bits(1)] {
        assert!((1.0 / ntu).is_infinite());
        for cr in [0.0_f64, 0.5, 1.0] {
            let e = both_mixed(ntu, cr).unwrap();
            assert!((0.0..=ntu).contains(&e), "ntu {ntu:e} cr {cr}: {e:e}");
        }
    }
}

/// Just below `ntu = 1/8` the result stays close to `ntu / (1 + ntu / 2)`, the first terms of
/// `1 / (h + c)` with `c` near `1 / ntu` and `h` near `1/2`, at `cr = 0`.
#[test]
fn both_mixed_small_ntu_is_near_its_first_terms() {
    for ntu in [1e-12_f64, 1e-8, 1e-4] {
        let e = both_mixed(ntu, 0.0).unwrap();
        let first = ntu / (1.0 + ntu / 2.0);
        assert!(
            (e - first).abs() <= ntu * ntu,
            "ntu {ntu:e}: {e:e} vs {first:e}"
        );
    }
}
