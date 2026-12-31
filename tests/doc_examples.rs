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
        (
            "numbers_with_an_uncertainty",
            include_str!("../docs/guide/numbers-with-an-uncertainty.md"),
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
    // Generated forms follow their plain function's documentation.
    let generated: String =
        std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated"))
            .unwrap()
            .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
            .collect();
    let generated_names: std::collections::BTreeSet<_> = generated
        .lines()
        .filter_map(|line| line.strip_prefix("pub fn "))
        .filter_map(|signature| signature.split(['(', '<']).next())
        .collect();
    assert!(readme.contains("Index of the functions at the crate root:"));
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
            .filter(|name| !generated_names.contains(name))
        {
            assert!(
                readme.contains(&format!("- [`{name}`](#{name}): returns ")),
                "missing {name}"
            );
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
        // The shared Languages line names pages supplied by other language rows.
        // tools/check_pages.py checks that line against the common navigation.
        let body = text
            .lines()
            .filter(|line| !line.starts_with("**Languages:**"))
            .collect::<Vec<_>>()
            .join("\n");
        for link in body.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let target = target.split('#').next().unwrap();
            if target.is_empty() {
                continue; // A link inside the page.
            }
            let base = "https://github.com/ricemath/ricemath-ht-hx/blob/main/";
            let resolved = match target.strip_prefix(base) {
                Some(local) => root.join(local).canonicalize(),
                None if target.starts_with("https://") => continue,
                None => page.parent().unwrap().join(target).canonicalize(),
            };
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
    let tasks = readme.split("\n## Functions\n").nth(1).unwrap();
    let tasks = tasks.split("\n### ").next().unwrap();
    let questions = index.split("## Which function do I need?").nth(1).unwrap();
    for link in tasks
        .split("](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/")
        .skip(1)
    {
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

// README examples: each block is copied into a function below and run.
// A test compares the README block with the copy and the printed result.

#[rustfmt::skip]
fn readme_run_quick_start_result() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example quick_start_result start
        use ricemath_ht_hx::{Arrangement, counterflow_effectiveness, rate};
        let ntu = 1.0_f64; // UA / Cmin, no unit.
        let cr = 1.0_f64; // Cmin / Cmax, no unit.
        let eps = counterflow_effectiveness(ntu, cr)?;
        println!("effectiveness {eps}");
        // Inlets in degrees C; capacity rates and UA in W/K.
        let rated = rate(
            Arrangement::Counterflow,
            100.0,
            20.0,
            2.0,
            2.0,
            2.0,
        )?;
        println!("duty {} W", rated.duty);
        println!(
            "hot out {}, cold out {}",
            rated.t_hot_out,
            rated.t_cold_out,
        );
        Ok(())
        // readme-example quick_start_result end
    };
    run().unwrap();
    out
}
#[rustfmt::skip]
fn readme_run_quick_start_error() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example quick_start_error start
        use ricemath_ht_hx::{Error, counterflow_effectiveness};
        // Cr must be in [0, 1]. Here Cmax / Cmin = 2 was given by mistake.
        match counterflow_effectiveness(1.5_f64, 2.0) {
            Ok(eps) => println!("effectiveness {eps:.4}"),
            Err(Error::InvalidInput { name, reason }) => {
                println!("bad {name}: {reason}");
            }
            Err(other) => println!("error: {other}"),
        }
        // readme-example quick_start_error end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_counterflow_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example counterflow_effectiveness start
        use ricemath_ht_hx::counterflow_effectiveness;
        let x = counterflow_effectiveness(1.5_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example counterflow_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_parallel_flow_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example parallel_flow_effectiveness start
        use ricemath_ht_hx::parallel_flow_effectiveness;
        let x = parallel_flow_effectiveness(1.5_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example parallel_flow_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_phase_change_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example phase_change_effectiveness start
        use ricemath_ht_hx::phase_change_effectiveness;
        let x = phase_change_effectiveness(1.5_f64)?;
        println!("{x:.4}");
        // readme-example phase_change_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_shell_tube_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example shell_tube_effectiveness start
        use ricemath_ht_hx::shell_tube_effectiveness;
        let x = shell_tube_effectiveness(1.5_f64, 0.5, 2)?;
        println!("{x:.4}");
        // readme-example shell_tube_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_crossflow_unmixed_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example crossflow_unmixed_effectiveness start
        use ricemath_ht_hx::crossflow_unmixed_effectiveness;
        let x = crossflow_unmixed_effectiveness(1.5_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example crossflow_unmixed_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_crossflow_unmixed_effectiveness_approx() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example crossflow_unmixed_effectiveness_approx start
        use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx;
        let x = crossflow_unmixed_effectiveness_approx(1.5_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example crossflow_unmixed_effectiveness_approx end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_crossflow_cmax_mixed_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example crossflow_cmax_mixed_effectiveness start
        use ricemath_ht_hx::crossflow_cmax_mixed_effectiveness;
        let x = crossflow_cmax_mixed_effectiveness(1.5_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example crossflow_cmax_mixed_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_crossflow_cmin_mixed_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example crossflow_cmin_mixed_effectiveness start
        use ricemath_ht_hx::crossflow_cmin_mixed_effectiveness;
        let x = crossflow_cmin_mixed_effectiveness(1.5_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example crossflow_cmin_mixed_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_crossflow_both_mixed_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example crossflow_both_mixed_effectiveness start
        use ricemath_ht_hx::crossflow_both_mixed_effectiveness;
        let x = crossflow_both_mixed_effectiveness(1.5_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example crossflow_both_mixed_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_counterflow_ntu() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example counterflow_ntu start
        use ricemath_ht_hx::counterflow_ntu;
        let x = counterflow_ntu(0.6_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example counterflow_ntu end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_parallel_flow_ntu() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example parallel_flow_ntu start
        use ricemath_ht_hx::parallel_flow_ntu;
        let x = parallel_flow_ntu(0.4_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example parallel_flow_ntu end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_phase_change_ntu() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example phase_change_ntu start
        use ricemath_ht_hx::phase_change_ntu;
        let x = phase_change_ntu(0.6_f64)?;
        println!("{x:.4}");
        // readme-example phase_change_ntu end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_shell_tube_ntu() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example shell_tube_ntu start
        use ricemath_ht_hx::shell_tube_ntu;
        let x = shell_tube_ntu(0.6_f64, 0.5, 2)?;
        println!("{x:.4}");
        // readme-example shell_tube_ntu end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_crossflow_unmixed_ntu() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example crossflow_unmixed_ntu start
        use ricemath_ht_hx::crossflow_unmixed_ntu;
        let x = crossflow_unmixed_ntu(0.6_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example crossflow_unmixed_ntu end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_crossflow_cmax_mixed_ntu() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example crossflow_cmax_mixed_ntu start
        use ricemath_ht_hx::crossflow_cmax_mixed_ntu;
        let x = crossflow_cmax_mixed_ntu(0.6_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example crossflow_cmax_mixed_ntu end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_crossflow_cmin_mixed_ntu() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example crossflow_cmin_mixed_ntu start
        use ricemath_ht_hx::crossflow_cmin_mixed_ntu;
        let x = crossflow_cmin_mixed_ntu(0.6_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example crossflow_cmin_mixed_ntu end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_crossflow_both_mixed_ntu() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example crossflow_both_mixed_ntu start
        use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_ntu;
        let x = crossflow_both_mixed_ntu(0.6_f64, 0.5);
        println!("{x:?}");
        // readme-example crossflow_both_mixed_ntu end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_crossflow_both_mixed_peak() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example crossflow_both_mixed_peak start
        use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_peak;
        let x = crossflow_both_mixed_peak(0.5_f64)?;
        println!("{x:.4?}");
        // readme-example crossflow_both_mixed_peak end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_series_counterflow_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example series_counterflow_effectiveness start
        use ricemath_ht_hx::shell_tube::series_counterflow_effectiveness;
        let x = series_counterflow_effectiveness(0.5_f64, 0.5, 3)?;
        println!("{x:.4}");
        // readme-example series_counterflow_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_series_counterflow_unit_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example series_counterflow_unit_effectiveness start
        use ricemath_ht_hx::shell_tube::series_counterflow_unit_effectiveness;
        let x = series_counterflow_unit_effectiveness(0.5_f64, 0.5, 3)?;
        println!("{x:.4}");
        // readme-example series_counterflow_unit_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_series_parallel_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example series_parallel_effectiveness start
        use ricemath_ht_hx::shell_tube::series_parallel_effectiveness;
        let x = series_parallel_effectiveness(0.5_f64, 0.5, 3)?;
        println!("{x:.4}");
        // readme-example series_parallel_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_series_parallel_unit_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example series_parallel_unit_effectiveness start
        use ricemath_ht_hx::shell_tube::series_parallel_unit_effectiveness;
        let x = series_parallel_unit_effectiveness(0.5_f64, 0.5, 3)?;
        println!("{x:.4}");
        // readme-example series_parallel_unit_effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_counterflow_temperatures_at() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example counterflow_temperatures_at start
        use ricemath_ht_hx::flow::counterflow_temperatures_at;
        let x = counterflow_temperatures_at(100.0_f64, 20.0, 2.0, 2.0, 2.0, 0.5)?;
        println!("{x:.4?}");
        // readme-example counterflow_temperatures_at end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_parallel_flow_temperatures_at() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example parallel_flow_temperatures_at start
        use ricemath_ht_hx::flow::parallel_flow_temperatures_at;
        let x = parallel_flow_temperatures_at(100.0_f64, 20.0, 2.0, 2.0, 2.0, 0.5)?;
        println!("{x:.4?}");
        // readme-example parallel_flow_temperatures_at end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_log_mean_temperature_difference() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example log_mean_temperature_difference start
        use ricemath_ht_hx::log_mean_temperature_difference;
        let x = log_mean_temperature_difference(40.0_f64, 20.0)?;
        println!("{x:.4}");
        // readme-example log_mean_temperature_difference end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_counterflow_lmtd() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example counterflow_lmtd start
        use ricemath_ht_hx::counterflow_lmtd;
        let x = counterflow_lmtd(100.0_f64, 60.0, 20.0, 50.0)?;
        println!("{x:.4}");
        // readme-example counterflow_lmtd end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_parallel_flow_lmtd() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example parallel_flow_lmtd start
        use ricemath_ht_hx::parallel_flow_lmtd;
        let x = parallel_flow_lmtd(100.0_f64, 60.0, 20.0, 40.0)?;
        println!("{x:.4}");
        // readme-example parallel_flow_lmtd end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_p_and_r() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example p_and_r start
        use ricemath_ht_hx::lmtd::p_and_r;
        let x = p_and_r(20.0_f64, 60.0, 100.0, 60.0)?;
        println!("{x:.4?}");
        // readme-example p_and_r end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_mean_temperature_difference() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example mean_temperature_difference start
        use ricemath_ht_hx::{Arrangement, lmtd::mean_temperature_difference};
        let x = mean_temperature_difference(Arrangement::Counterflow, 100.0_f64, 60.0, 20.0, 50.0)?;
        println!("{x:.4}");
        // readme-example mean_temperature_difference end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_ua_from_temperatures() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example ua_from_temperatures start
        use ricemath_ht_hx::{Arrangement, lmtd::ua_from_temperatures};
        let x = ua_from_temperatures(Arrangement::Counterflow, 100.0_f64, 60.0, 20.0, 50.0, 60.0)?;
        println!("{x:.4}");
        // readme-example ua_from_temperatures end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_shell_tube_correction_factor() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example shell_tube_correction_factor start
        use ricemath_ht_hx::shell_tube_correction_factor;
        let x = shell_tube_correction_factor(0.5_f64, 1.0, 1)?;
        println!("{x:.4}");
        // readme-example shell_tube_correction_factor end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_shell_tube_max_p() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example shell_tube_max_p start
        use ricemath_ht_hx::shell_tube_max_p;
        let x = shell_tube_max_p(1.0_f64, 1)?;
        println!("{x:.4}");
        // readme-example shell_tube_max_p end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_correction_factor() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example correction_factor start
        use ricemath_ht_hx::{Arrangement, correction::correction_factor};
        let x = correction_factor(Arrangement::ShellTube { shell_passes: 1 }, 0.5_f64, 1.0)?;
        println!("{x:.4}");
        // readme-example correction_factor end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_effectiveness() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example effectiveness start
        use ricemath_ht_hx::{Arrangement, effectiveness};
        let x = effectiveness(Arrangement::Counterflow, 1.5_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example effectiveness end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_rate() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example rate start
        use ricemath_ht_hx::{Arrangement, rate};
        let x = rate(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 2.0, 2.0)?;
        println!("{x:.4?}");
        // readme-example rate end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_ntu() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example ntu start
        use ricemath_ht_hx::{Arrangement, rating::ntu};
        let x = ntu(Arrangement::Counterflow, 0.6_f64, 0.5)?;
        println!("{x:.4}");
        // readme-example ntu end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_size_ua() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example size_ua start
        use ricemath_ht_hx::{Arrangement, rating::size_ua};
        let x = size_ua(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 2.0, 40.0)?;
        println!("{x:.4}");
        // readme-example size_ua end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_from_f64() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example from_f64 start
        use ricemath_ht_hx::Float;
        let x = <f32 as Float>::from_f64(0.1);
        println!("{x}");
        // readme-example from_f64 end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_to_f64() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example to_f64 start
        use ricemath_ht_hx::Float;
        let x = Float::to_f64(1.5_f32);
        println!("{x}");
        // readme-example to_f64 end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_abs() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example abs start
        use ricemath_ht_hx::Float;
        let x = Float::abs(-2.5_f64);
        println!("{x}");
        // readme-example abs end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_min() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example min start
        use ricemath_ht_hx::Float;
        let x = Float::min(1.0_f64, 2.0);
        println!("{x}");
        // readme-example min end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_max() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example max start
        use ricemath_ht_hx::Float;
        let x = Float::max(1.0_f64, 2.0);
        println!("{x}");
        // readme-example max end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_sqrt() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example sqrt start
        use ricemath_ht_hx::Float;
        let x = Float::sqrt(2.0_f64);
        println!("{x:.6}");
        // readme-example sqrt end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_exp() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example exp start
        use ricemath_ht_hx::Float;
        let x = Float::exp(1.0_f64);
        println!("{x:.6}");
        // readme-example exp end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_exp_m1() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example exp_m1 start
        use ricemath_ht_hx::Float;
        let x = Float::exp_m1(1.0e-10_f64);
        println!("{x:e}");
        // readme-example exp_m1 end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_ln() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example ln start
        use ricemath_ht_hx::Float;
        let x = Float::ln(10.0_f64);
        println!("{x:.6}");
        // readme-example ln end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_ln_1p() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example ln_1p start
        use ricemath_ht_hx::Float;
        let x = Float::ln_1p(1.0e-10_f64);
        println!("{x:e}");
        // readme-example ln_1p end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_is_nan() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example is_nan start
        use ricemath_ht_hx::Float;
        let x = Float::is_nan(f64::NAN);
        println!("{x}");
        // readme-example is_nan end
        Ok(())
    };
    run().unwrap();
    out
}
fn readme_run_is_finite() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {
            writeln!(out, $($t)*).unwrap()
        };
    }
    let mut run = || -> Result<(), ricemath_ht_hx::Error> {
        // readme-example is_finite start
        use ricemath_ht_hx::Float;
        let x = Float::is_finite(f64::INFINITY);
        println!("{x}");
        // readme-example is_finite end
        Ok(())
    };
    run().unwrap();
    out
}

type ReadmeRunner = (&'static str, fn() -> String);

const README_RUNNERS: [ReadmeRunner; 51] = [
    ("quick_start_result", readme_run_quick_start_result),
    ("quick_start_error", readme_run_quick_start_error),
    (
        "counterflow_effectiveness",
        readme_run_counterflow_effectiveness,
    ),
    (
        "parallel_flow_effectiveness",
        readme_run_parallel_flow_effectiveness,
    ),
    (
        "phase_change_effectiveness",
        readme_run_phase_change_effectiveness,
    ),
    (
        "shell_tube_effectiveness",
        readme_run_shell_tube_effectiveness,
    ),
    (
        "crossflow_unmixed_effectiveness",
        readme_run_crossflow_unmixed_effectiveness,
    ),
    (
        "crossflow_unmixed_effectiveness_approx",
        readme_run_crossflow_unmixed_effectiveness_approx,
    ),
    (
        "crossflow_cmax_mixed_effectiveness",
        readme_run_crossflow_cmax_mixed_effectiveness,
    ),
    (
        "crossflow_cmin_mixed_effectiveness",
        readme_run_crossflow_cmin_mixed_effectiveness,
    ),
    (
        "crossflow_both_mixed_effectiveness",
        readme_run_crossflow_both_mixed_effectiveness,
    ),
    ("counterflow_ntu", readme_run_counterflow_ntu),
    ("parallel_flow_ntu", readme_run_parallel_flow_ntu),
    ("phase_change_ntu", readme_run_phase_change_ntu),
    ("shell_tube_ntu", readme_run_shell_tube_ntu),
    ("crossflow_unmixed_ntu", readme_run_crossflow_unmixed_ntu),
    (
        "crossflow_cmax_mixed_ntu",
        readme_run_crossflow_cmax_mixed_ntu,
    ),
    (
        "crossflow_cmin_mixed_ntu",
        readme_run_crossflow_cmin_mixed_ntu,
    ),
    (
        "crossflow_both_mixed_ntu",
        readme_run_crossflow_both_mixed_ntu,
    ),
    (
        "crossflow_both_mixed_peak",
        readme_run_crossflow_both_mixed_peak,
    ),
    (
        "series_counterflow_effectiveness",
        readme_run_series_counterflow_effectiveness,
    ),
    (
        "series_counterflow_unit_effectiveness",
        readme_run_series_counterflow_unit_effectiveness,
    ),
    (
        "series_parallel_effectiveness",
        readme_run_series_parallel_effectiveness,
    ),
    (
        "series_parallel_unit_effectiveness",
        readme_run_series_parallel_unit_effectiveness,
    ),
    (
        "counterflow_temperatures_at",
        readme_run_counterflow_temperatures_at,
    ),
    (
        "parallel_flow_temperatures_at",
        readme_run_parallel_flow_temperatures_at,
    ),
    (
        "log_mean_temperature_difference",
        readme_run_log_mean_temperature_difference,
    ),
    ("counterflow_lmtd", readme_run_counterflow_lmtd),
    ("parallel_flow_lmtd", readme_run_parallel_flow_lmtd),
    ("p_and_r", readme_run_p_and_r),
    (
        "mean_temperature_difference",
        readme_run_mean_temperature_difference,
    ),
    ("ua_from_temperatures", readme_run_ua_from_temperatures),
    (
        "shell_tube_correction_factor",
        readme_run_shell_tube_correction_factor,
    ),
    ("shell_tube_max_p", readme_run_shell_tube_max_p),
    ("correction_factor", readme_run_correction_factor),
    ("effectiveness", readme_run_effectiveness),
    ("rate", readme_run_rate),
    ("ntu", readme_run_ntu),
    ("size_ua", readme_run_size_ua),
    ("from_f64", readme_run_from_f64),
    ("to_f64", readme_run_to_f64),
    ("abs", readme_run_abs),
    ("min", readme_run_min),
    ("max", readme_run_max),
    ("sqrt", readme_run_sqrt),
    ("exp", readme_run_exp),
    ("exp_m1", readme_run_exp_m1),
    ("ln", readme_run_ln),
    ("ln_1p", readme_run_ln_1p),
    ("is_nan", readme_run_is_nan),
    ("is_finite", readme_run_is_finite),
];

fn readme_examples() -> Vec<(Vec<String>, String)> {
    let lines: Vec<&str> = include_str!("../README.md").lines().collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        if lines[at].trim() != "```rust" {
            at += 1;
            continue;
        }
        let start = at + 1;
        let mut end = start;
        while lines[end].trim() != "```" {
            end += 1;
        }
        let mut next = end + 1;
        while lines.get(next).is_some_and(|line| line.trim().is_empty()) {
            next += 1;
        }
        at = end + 1;
        if lines.get(next).map(|line| line.trim()) != Some("Printed result:") {
            continue;
        }
        next += 1;
        while lines[next].trim().is_empty() {
            next += 1;
        }
        assert_eq!(lines[next].trim(), "```text");
        let first = next + 1;
        let mut last = first;
        while lines[last].trim() != "```" {
            last += 1;
        }
        let mut code: Vec<String> = lines[start..end]
            .iter()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect();
        if code.iter().any(|line| line.starts_with("fn main")) {
            code.retain(|line| !line.starts_with("fn main"));
            code.pop();
        }
        let printed: Vec<&str> = lines[first..last].iter().map(|line| line.trim()).collect();
        found.push((code, printed.join("\n")));
        at = last + 1;
    }
    found
}

#[test]
fn readme_examples_run_and_give_the_printed_result() {
    // Given each README example, when its tested copy runs, then it prints the result shown.
    let source = include_str!("doc_examples.rs");
    let examples = readme_examples();
    assert_eq!(examples.len(), README_RUNNERS.len(), "example count");
    for ((id, run), (code, printed)) in README_RUNNERS.iter().zip(examples) {
        let start = format!("// readme-example {id} start\n");
        let end = format!("// readme-example {id} end\n");
        let copy = source
            .split_once(&start)
            .unwrap()
            .1
            .split_once(&end)
            .unwrap()
            .0;
        let copy: Vec<String> = copy
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        assert_eq!(
            copy, code,
            "README example {id} differs from its tested copy"
        );
        assert_eq!(
            run().trim(),
            printed.trim(),
            "README example {id} prints other text"
        );
    }
}

/// Given benchmark docs, when read, then each size and type has all three timings.
#[test]
fn benchmark_document_table() {
    let doc = std::fs::read_to_string("docs/benchmarks.md").unwrap();
    assert!(doc.contains("cargo bench --offline --locked -j 2 --bench batch"));
    assert!(doc.contains("RICEMATH_HX_FORCE_SCALAR=1"));
    assert!(doc.contains("rustc "));
    assert!(doc.contains("Processor family:"));
    assert!(doc.contains("| Function | Type | Elements | Scalar loop (ns/element) | Batch scalar (ns/element) | Batch SIMD (ns/element) |"));
    let rows: Vec<_> = doc
        .lines()
        .filter(|l| l.starts_with("| p_and_r_batch |"))
        .collect();
    assert_eq!(rows.len(), 6);
    for kind in ["f32", "f64"] {
        for count in ["64", "1000", "100000"] {
            let prefix = format!("| p_and_r_batch | {kind} | {count} |");
            let found: Vec<_> = rows.iter().filter(|r| r.starts_with(&prefix)).collect();
            assert_eq!(found.len(), 1);
            let cells: Vec<_> = found[0].split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 8);
            for cell in &cells[4..7] {
                let timing: f64 = cell.parse().unwrap();
                assert!(timing.is_finite() && timing > 0.0);
            }
        }
    }
}

/// Given the README, when read, then it explains SIMD selection and identical bits.
#[test]
fn readme_simd_feature() {
    let doc = std::fs::read_to_string("README.md").unwrap();
    assert!(doc.contains("features = [\"simd\"]"));
    assert!(doc.contains("p_and_r_batch"));
    assert!(doc.contains("AVX2") && doc.contains("NEON"));
    assert!(doc.contains("same bits as the scalar function"));
    assert!(doc.contains("docs/benchmarks.md"));
}

#[test]
fn numbers_with_an_uncertainty_block_1() {
    use ricemath_ht_hx::counterflow_effectiveness;
    use ricemath_ht_hx::uncertain::Measured;
    use ricemath_ht_hx::uncertain_part3::counterflow_effectiveness_u;
    // Plain call.
    let plain = counterflow_effectiveness(2.0_f64, 0.5).unwrap();
    // Uncertain call: one measured number (value, std_dev) for each input, in the same order.
    let ntu = Measured::new(2.0_f64, 0.01).unwrap();
    let cr = Measured::exact(0.5_f64);
    let result = counterflow_effectiveness_u(ntu, cr).unwrap();
    assert_eq!(result.value, plain); // the same bits as the plain call
    println!("{plain}"); // 0.7746003264394359
    println!("{result}"); // 0.7746003264394359 +/- 0.001381023432008865
    // A warning: ntu of 0.01 with std_dev 0.01 is within 2 standard deviations of its limit 0.
    let near = counterflow_effectiveness_u(Measured::new(0.01_f64, 0.01).unwrap(), cr).unwrap();
    println!("{near}"); // 0.00992553778839195 +/- 0.009851609514676063 (warning: near_limit: ntu)
    // A bad std_dev.
    let bad = Measured::new(2.0_f64, -1.0).unwrap_err();
    println!("{bad}"); // std_dev is negative, infinite or NaN
}

#[test]
fn numbers_with_an_uncertainty_page_outputs_match_the_calls() {
    // Given the example on the new page, when the calls run, then each printed output equals the page.
    use ricemath_ht_hx::counterflow_effectiveness;
    use ricemath_ht_hx::uncertain::Measured;
    use ricemath_ht_hx::uncertain_part3::counterflow_effectiveness_u;
    let page = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
    let plain = counterflow_effectiveness(2.0_f64, 0.5).unwrap();
    let cr = Measured::exact(0.5_f64);
    let result = counterflow_effectiveness_u(Measured::new(2.0_f64, 0.01).unwrap(), cr).unwrap();
    let near = counterflow_effectiveness_u(Measured::new(0.01_f64, 0.01).unwrap(), cr).unwrap();
    let bad = Measured::new(2.0_f64, -1.0).unwrap_err();
    for (printed, comment) in [
        (format!("{plain}"), "// "),
        (format!("{result}"), "// "),
        (format!("{near}"), "// "),
        (format!("{bad}"), "// "),
    ] {
        assert!(
            page.contains(&format!("{comment}{printed}")),
            "page lacks {printed}"
        );
    }
}

#[test]
fn numbers_with_an_uncertainty_page_order_and_links() {
    // Given the page, when read, then the second section says nothing changes, the index links it.
    let page = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
    let headings: Vec<&str> = page.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(headings[1], "## Without uncertainty nothing changes");
    let readme = include_str!("../README.md");
    let plain = readme.find("## Quick start").unwrap();
    let later = readme.find("## Numbers with an uncertainty").unwrap();
    assert!(plain < later);
    assert!(!readme[..later].contains("Measured"));
    assert!(include_str!("../docs/guide/index.md").contains("(numbers-with-an-uncertainty.md)"));
}
