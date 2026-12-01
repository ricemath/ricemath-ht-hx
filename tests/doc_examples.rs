//! Runnable README examples and checks for the README function index.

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
