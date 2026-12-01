//! Runnable README and guide examples and checks for the README function index.

#[test]
fn guide_rust_blocks_match_runnable_test_bodies() {
    // Given each guide, when its Rust block changes, then its runnable test must match.
    let tests = include_str!("doc_examples.rs");
    for (page, guide) in [
        (
            "effectiveness_from_ntu",
            include_str!("../docs/guide/effectiveness-from-ntu.md"),
        ),
        (
            "ntu_from_effectiveness",
            include_str!("../docs/guide/ntu-from-effectiveness.md"),
        ),
        (
            "shell_and_tube_effectiveness",
            include_str!("../docs/guide/shell-and-tube-effectiveness.md"),
        ),
        (
            "crossflow_effectiveness",
            include_str!("../docs/guide/crossflow-effectiveness.md"),
        ),
        (
            "shell_and_tube_lmtd_correction_factor",
            include_str!("../docs/guide/shell-and-tube-lmtd-correction-factor.md"),
        ),
        (
            "heat_exchanger_duty_and_outlet_temperatures",
            include_str!("../docs/guide/heat-exchanger-duty-and-outlet-temperatures.md"),
        ),
        (
            "log_mean_temperature_difference",
            include_str!("../docs/guide/log-mean-temperature-difference.md"),
        ),
    ] {
        assert!(
            guide.contains("```rust\n"),
            "{page} needs a runnable example"
        );
        for (index, block) in guide.split("```rust\n").skip(1).enumerate() {
            let example = block.split("\n```").next().unwrap();
            let body = example
                .split_once(" {\n")
                .unwrap()
                .1
                .strip_suffix("\n}")
                .unwrap();
            let name = format!("fn {page}_block_{}()", index + 1);
            let test = tests.split_once(&name).unwrap().1;
            let test_body = test
                .split_once(" {\n")
                .unwrap()
                .1
                .split("\n}")
                .next()
                .unwrap();
            let unindented = test_body
                .lines()
                .map(|line| line.strip_prefix("    ").unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n");
            let expected = body
                .lines()
                .map(|line| line.strip_prefix("    ").unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(unindented, expected, "{page} block {} differs", index + 1);
            assert!(
                example.starts_with("fn main()"),
                "{page}: put imports inside main so they are tested too"
            );
        }
    }
}

#[test]
fn guide_edge_inputs_and_errors() {
    // Given guide domains, when using boundary inputs, then results and errors agree.
    use ricemath_ht_hx::{
        Error, counterflow_effectiveness, crossflow_unmixed_effectiveness,
        log_mean_temperature_difference, parallel_flow_lmtd, parallel_flow_ntu, phase_change_ntu,
        shell_tube_effectiveness,
    };
    assert_eq!(counterflow_effectiveness(1.0_f32, 1.0), Ok(0.5));
    assert_eq!(counterflow_effectiveness(0.0_f64, 0.5), Ok(0.0));
    assert_eq!(log_mean_temperature_difference(30.0_f32, 30.0), Ok(30.0));
    assert!(matches!(
        counterflow_effectiveness(1.0_f64, 2.0),
        Err(Error::InvalidInput { name: "cr", .. })
    ));
    assert!(matches!(
        parallel_flow_ntu(0.5_f32, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        phase_change_ntu(1.0_f64),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        shell_tube_effectiveness(1.0_f64, 0.5, 0),
        Err(Error::InvalidInput {
            name: "shell_passes",
            ..
        })
    ));
    assert!(matches!(
        crossflow_unmixed_effectiveness(1e6_f64 + 1.0, 0.5),
        Err(Error::InvalidInput { name: "ntu", .. })
    ));
    assert!(matches!(
        log_mean_temperature_difference(0.0_f64, 30.0),
        Err(Error::InvalidInput { name: "dt_a", .. })
    ));
    assert!(matches!(
        parallel_flow_lmtd(100.0_f64, 60.0, 20.0, 60.0),
        Err(Error::NoValue { .. })
    ));
}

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
    use ricemath_ht_hx::{Error, phase_change_effectiveness};
    use ricemath_ht_hx::{counterflow_effectiveness, parallel_flow_effectiveness};
    let (ua, c_min, c_max) = (1500.0_f64, 1000.0, 2000.0); // all W/K
    let (ntu, cr) = (ua / c_min, c_min / c_max); // 1.5 and 0.5
    println!("counterflow   {:.4}", counterflow_effectiveness(ntu, cr)?); // 0.6908
    println!("parallel flow {:.4}", parallel_flow_effectiveness(ntu, cr)?); // 0.5964
    println!("phase change  {:.4}", phase_change_effectiveness(ntu)?); // 0.7769
    // Invalid input: Cmax / Cmin = 2 supplied by mistake.
    if let Err(Error::InvalidInput { name, reason }) = counterflow_effectiveness(ntu, 2.0) {
        println!("bad {name}: {reason}");
    }
    Ok(())
}

#[test]
fn ntu_from_effectiveness_block_1() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{Error, counterflow_ntu, parallel_flow_ntu, phase_change_ntu};
    let (eps, cr, c_min) = (0.6_f64, 0.5, 1000.0); // c_min in W/K
    let ntu = counterflow_ntu(eps, cr)?;
    println!("counterflow   NTU {ntu:.4}, UA {:.1} W/K", ntu * c_min); // 1.1192, 1119.2
    println!("parallel flow NTU {:.4}", parallel_flow_ntu(eps, cr)?); // 1.5351
    println!("phase change  NTU {:.4}", phase_change_ntu(eps)?); // 0.9163
    // Unattainable: the parallel-flow limit at cr = 0.5 is 1 / 1.5.
    if let Err(Error::NoValue { reason }) = parallel_flow_ntu(0.8, cr) {
        println!("no NTU: {reason}");
    }
    Ok(())
}

#[test]
fn shell_and_tube_effectiveness_block_1() -> Result<(), ricemath_ht_hx::Error> {
    // `ntu` is for the whole exchanger, not one shell.
    use ricemath_ht_hx::{shell_tube_effectiveness, shell_tube_ntu};
    let (ua, c_min, c_max) = (1500.0_f64, 1000.0, 2000.0); // all W/K
    let (ntu, cr) = (ua / c_min, c_min / c_max);
    // Effectiveness for 1, 2, 4 shells: 0.6385, 0.6768, 0.6872; NTU back: 1.5000.
    for shells in [1_u32, 2, 4] {
        let eps = shell_tube_effectiveness(ntu, cr, shells)?;
        let back = shell_tube_ntu(eps, cr, shells)?;
        println!("{shells} shell(s): effectiveness {eps:.4}, NTU {back:.4}");
    }
    // A target that the shells may not reach.
    for shells in [1_u32, 2] {
        match shell_tube_ntu(0.8, cr, shells) {
            Ok(ntu) => println!("{shells} shell(s): NTU {ntu:.4}"),
            Err(error) => println!("{shells} shell(s): {error}"),
        }
    }
    Ok(())
}

#[test]
fn crossflow_effectiveness_block_1() -> Result<(), ricemath_ht_hx::Error> {
    // Name the mixed stream by its capacity rate, not by hot or cold.
    use ricemath_ht_hx::{Error, crossflow_unmixed_effectiveness, crossflow_unmixed_ntu};
    use ricemath_ht_hx::{crossflow_both_mixed_effectiveness, crossflow_cmax_mixed_effectiveness};
    use ricemath_ht_hx::{crossflow_cmax_mixed_ntu, crossflow_cmin_mixed_effectiveness};
    let (ua, c_min, c_max) = (1500.0_f64, 1000.0, 2000.0); // all W/K
    let (ntu, cr) = (ua / c_min, c_min / c_max);
    let unmixed = crossflow_unmixed_effectiveness(ntu, cr)?;
    println!("both unmixed {unmixed:.4}"); // 0.6597
    let larger_mixed = crossflow_cmax_mixed_effectiveness(ntu, cr)?;
    println!("Cmax mixed   {larger_mixed:.4}"); // 0.6438
    let smaller_mixed = crossflow_cmin_mixed_effectiveness(ntu, cr)?;
    println!("Cmin mixed   {smaller_mixed:.4}"); // 0.6519
    let both = crossflow_both_mixed_effectiveness(ntu, cr)?;
    println!("both mixed   {both:.4}"); // 0.6377
    println!("unmixed NTU  {:.4}", crossflow_unmixed_ntu(unmixed, cr)?); // 1.5000
    if let Err(Error::NoValue { reason }) = crossflow_cmax_mixed_ntu(0.9, cr) {
        println!("no NTU: {reason}"); // 0.9 is above the limit at cr = 0.5
    }
    Ok(())
}

#[test]
fn log_mean_temperature_difference_block_1() -> Result<(), ricemath_ht_hx::Error> {
    // Temperatures here are in degrees C, so each result is in K.
    use ricemath_ht_hx::{Error, parallel_flow_lmtd};
    use ricemath_ht_hx::{counterflow_lmtd, log_mean_temperature_difference};
    let direct = log_mean_temperature_difference(60.0_f64, 30.0)?; // K, K
    // Order: hot in, hot out, cold in, cold out (degrees C).
    let counter = counterflow_lmtd(100.0_f64, 60.0, 20.0, 50.0)?;
    let parallel = parallel_flow_lmtd(100.0_f64, 60.0, 20.0, 50.0)?;
    println!("end differences {direct:.4} K"); // 43.2809
    println!("counterflow     {counter:.4} K"); // 44.8142
    println!("parallel flow   {parallel:.4} K"); // 33.6629
    // Temperature cross: the cold outlet is hotter than the hot outlet.
    if let Err(Error::NoValue { reason }) = parallel_flow_lmtd(100.0_f64, 60.0, 20.0, 70.0) {
        println!("no LMTD: {reason}");
    }
    Ok(())
}

#[test]
fn readme_and_guide_links_resolve_inside_repository() {
    // Given README and guides, when following each link, then its local target exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md")),
    );
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let target = target.split('#').next().unwrap();
            let resolved = page.parent().unwrap().join(target).canonicalize();
            assert!(resolved.is_ok(), "{}: broken link {target}", page.display());
            assert!(
                resolved.unwrap().starts_with(root),
                "link outside repository"
            );
        }
    }
}

#[test]
fn guide_index_covers_readme_tasks_and_search_questions() {
    // Given README task groups, when reading the index, then each has a question and page.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    let readme = include_str!("../README.md");
    let tasks = readme.split("## What you can compute").nth(1).unwrap();
    let tasks = tasks.split("## Install").next().unwrap();
    let questions = index.split("## Which function do I need?").nth(1).unwrap();
    for link in tasks.split("](docs/guide/").skip(1) {
        let page = link.split(')').next().unwrap();
        if page != "index.md" {
            assert!(index.contains(&format!("]({page})")), "unindexed {page}");
            assert!(
                questions.contains(&format!("]({page})")),
                "no question for {page}"
            );
        }
    }
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let name = path.file_name().unwrap().to_str().unwrap();
            assert!(name == "index.md" || index.contains(&format!("]({name})")));
        }
    }
}

#[test]
fn shell_and_tube_lmtd_correction_factor_block_1() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{Error, counterflow_lmtd};
    use ricemath_ht_hx::{shell_tube_correction_factor, shell_tube_max_p};
    let (hot_in, hot_out, cold_in, cold_out) = (100.0_f64, 60.0, 20.0, 60.0); // degrees C
    let (c_hot, c_cold) = (2.0, 2.0); // W/K
    let p = (cold_out - cold_in) / (hot_in - cold_in);
    let r = c_cold / c_hot;
    let shells = 1;
    let limit = shell_tube_max_p(r, shells)?;
    assert!(p < limit);
    let f = shell_tube_correction_factor(p, r, shells)?;
    assert!(f > 0.0 && f <= 1.0);
    let lmtd = counterflow_lmtd(hot_in, hot_out, cold_in, cold_out)?; // K
    let duty = c_cold * (cold_out - cold_in); // W
    let ua = duty / (f * lmtd); // W/K
    println!("F {f}, limiting P {limit}, required UA {ua} W/K");
    assert!(matches!(
        shell_tube_correction_factor(1.0_f64, r, shells),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}

#[test]
fn heat_exchanger_duty_and_outlet_temperatures_block_1() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{Arrangement, effectiveness, rate};
    let arrangement = Arrangement::Counterflow;
    let (hot_in, cold_in) = (100.0_f64, 20.0); // degrees C
    let (c_hot, c_cold, ua) = (2.0, 2.0, 2.0); // W/K
    let c_min = c_hot; // Equal capacity rates in this example.
    let eps = effectiveness(arrangement, ua / c_min, c_min / c_cold)?;
    let rated = rate(arrangement, hot_in, cold_in, c_hot, c_cold, ua)?;
    assert_eq!(eps, 0.5);
    assert_eq!(rated.duty, 80.0); // W
    assert_eq!((rated.t_hot_out, rated.t_cold_out), (60.0, 60.0)); // degrees C
    assert_eq!(c_hot * (hot_in - rated.t_hot_out), rated.duty);
    assert_eq!(c_cold * (rated.t_cold_out - cold_in), rated.duty);
    // Zero conductance gives no heat transfer.
    let idle = rate(arrangement, hot_in, cold_in, c_hot, c_cold, 0.0)?;
    assert_eq!(idle.duty, 0.0);
    assert_eq!((idle.t_hot_out, idle.t_cold_out), (hot_in, cold_in));
    Ok(())
}
