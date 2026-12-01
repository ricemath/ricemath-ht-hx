//! Runnable README and guide examples and checks for the README function index.
#![expect(
    clippy::print_stdout,
    reason = "the guide examples print their results, and each test copies a block body"
)]

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{Arrangement, counterflow_effectiveness, rate};
    let ntu = 1.0_f64; // UA / Cmin, dimensionless.
    let cr = 1.0_f64; // Cmin / Cmax, dimensionless.
    let eps = counterflow_effectiveness(ntu, cr)?;
    assert_eq!(eps, 0.5);
    // Inlets in degrees C; capacity rates and UA in W/K.
    let rated = rate(Arrangement::Counterflow, 100.0, 20.0, 2.0, 2.0, 2.0)?;
    assert_eq!(rated.duty, 80.0); // W.
    assert_eq!((rated.t_hot_out, rated.t_cold_out), (60.0, 60.0)); // degrees C.
    Ok(())
}

#[test]
fn readme_indexes_every_root_function_with_units() {
    // Given the root re-exports, when reading the index, then every function has a row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    assert!(readme.contains("| Function | Returns (units) | Main inputs (units) | Note |"));
    let exports = root
        .split("// Every public function, at the crate root.")
        .nth(1)
        .unwrap();
    for statement in exports.split(';').filter(|s| s.contains("pub use")) {
        let names = statement.split("::").nth(1).unwrap();
        for name in names
            .split([',', '{', '}'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
        }
    }
}

#[test]
fn effectiveness_from_ntu_block_1() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{
        counterflow_effectiveness, parallel_flow_effectiveness, phase_change_effectiveness,
    };
    let (ua, c_min, c_max) = (1500.0_f64, 1000.0, 2000.0); // all W/K
    let (ntu, cr) = (ua / c_min, c_min / c_max); // 1.5 and 0.5
    println!("counterflow   {:.4}", counterflow_effectiveness(ntu, cr)?);
    println!("parallel flow {:.4}", parallel_flow_effectiveness(ntu, cr)?);
    println!("phase change  {:.4}", phase_change_effectiveness(ntu)?);
    Ok(())
}

#[test]
fn effectiveness_from_ntu_block_2() {
    use ricemath_ht_hx::{Error, counterflow_effectiveness};
    // Cmax / Cmin = 2 supplied by mistake.
    match counterflow_effectiveness(1.5_f64, 2.0) {
        Ok(eps) => println!("effectiveness {eps}"),
        Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
        Err(other) => println!("{other}"),
    }
}

#[test]
fn ntu_from_effectiveness_block_1() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{counterflow_ntu, parallel_flow_ntu, phase_change_ntu};
    let (eps, cr, c_min) = (0.6_f64, 0.5, 1000.0); // c_min in W/K
    let ntu = counterflow_ntu(eps, cr)?;
    println!("counterflow   NTU {ntu:.4}, UA {:.1} W/K", ntu * c_min);
    println!("parallel flow NTU {:.4}", parallel_flow_ntu(eps, cr)?);
    println!("phase change  NTU {:.4}", phase_change_ntu(eps)?);
    Ok(())
}

#[test]
fn ntu_from_effectiveness_block_2() {
    use ricemath_ht_hx::{Error, parallel_flow_ntu};
    // The parallel-flow limit at cr = 0.5 is 1 / 1.5.
    match parallel_flow_ntu(0.8_f64, 0.5) {
        Ok(ntu) => println!("NTU {ntu}"),
        Err(Error::NoValue { reason }) => println!("no NTU: {reason}"),
        Err(other) => println!("{other}"),
    }
}

#[test]
fn shell_and_tube_effectiveness_block_1() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{shell_tube_effectiveness, shell_tube_ntu};
    let (ua, c_min, c_max) = (1500.0_f64, 1000.0, 2000.0); // all W/K
    let (ntu, cr) = (ua / c_min, c_min / c_max);
    for shells in [1_u32, 2, 4] {
        let eps = shell_tube_effectiveness(ntu, cr, shells)?;
        let back = shell_tube_ntu(eps, cr, shells)?;
        println!("{shells} shell(s): effectiveness {eps:.4}, NTU {back:.4}");
    }
    Ok(())
}

#[test]
fn shell_and_tube_effectiveness_block_2() {
    use ricemath_ht_hx::{Error, shell_tube_ntu};
    for shells in [1_u32, 2] {
        match shell_tube_ntu(0.8_f64, 0.5, shells) {
            Ok(ntu) => println!("{shells} shell(s): NTU {ntu:.4}"),
            Err(Error::NoValue { reason }) => println!("{shells} shell(s): {reason}"),
            Err(other) => println!("{other}"),
        }
    }
}

#[test]
fn crossflow_effectiveness_block_1() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{
        crossflow_both_mixed_effectiveness, crossflow_cmax_mixed_effectiveness,
        crossflow_cmin_mixed_effectiveness, crossflow_unmixed_effectiveness, crossflow_unmixed_ntu,
    };
    let (ua, c_min, c_max) = (1500.0_f64, 1000.0, 2000.0); // all W/K
    let (ntu, cr) = (ua / c_min, c_min / c_max);
    let unmixed = crossflow_unmixed_effectiveness(ntu, cr)?;
    println!("both unmixed {unmixed:.4}");
    println!(
        "Cmax mixed   {:.4}",
        crossflow_cmax_mixed_effectiveness(ntu, cr)?
    );
    println!(
        "Cmin mixed   {:.4}",
        crossflow_cmin_mixed_effectiveness(ntu, cr)?
    );
    println!(
        "both mixed   {:.4}",
        crossflow_both_mixed_effectiveness(ntu, cr)?
    );
    println!("unmixed NTU  {:.4}", crossflow_unmixed_ntu(unmixed, cr)?);
    Ok(())
}

#[test]
fn crossflow_effectiveness_block_2() {
    use ricemath_ht_hx::{Error, crossflow_cmax_mixed_ntu};
    match crossflow_cmax_mixed_ntu(0.9_f64, 0.5) {
        Ok(ntu) => println!("NTU {ntu}"),
        Err(Error::NoValue { reason }) => println!("no NTU: {reason}"),
        Err(other) => println!("{other}"),
    }
}

#[test]
fn log_mean_temperature_difference_block_1() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{counterflow_lmtd, log_mean_temperature_difference, parallel_flow_lmtd};
    let direct = log_mean_temperature_difference(60.0_f64, 30.0)?; // K, K
    // Order: hot in, hot out, cold in, cold out (degrees C).
    let counter = counterflow_lmtd(100.0_f64, 60.0, 20.0, 50.0)?;
    let parallel = parallel_flow_lmtd(100.0_f64, 60.0, 20.0, 50.0)?;
    println!("end differences {direct:.4} K");
    println!("counterflow     {counter:.4} K");
    println!("parallel flow   {parallel:.4} K");
    Ok(())
}

#[test]
fn log_mean_temperature_difference_block_2() {
    use ricemath_ht_hx::{Error, parallel_flow_lmtd};
    // The cold outlet is hotter than the hot outlet.
    match parallel_flow_lmtd(100.0_f64, 60.0, 20.0, 70.0) {
        Ok(lmtd) => println!("{lmtd} K"),
        Err(Error::NoValue { reason }) => println!("no LMTD: {reason}"),
        Err(other) => println!("{other}"),
    }
}
