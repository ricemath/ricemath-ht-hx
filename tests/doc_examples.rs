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
            assert!(
                readme.contains(&format!("| [`{name}`](#{name}) |")),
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
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let target = target.split('#').next().unwrap();
            if target.is_empty() {
                continue;
            }
            let target = target
                .strip_prefix("https://github.com/ricemath/ricemath-ht-hx/blob/main/")
                .unwrap_or(target);
            if target.starts_with("https://") {
                continue;
            }
            let page = if target == link.split(')').next().unwrap().split('#').next().unwrap()
                && !page.ends_with("README.md")
            {
                page.clone()
            } else {
                root.join("README.md")
            };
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
    let tasks = readme.split("## What you can calculate").nth(1).unwrap();
    let tasks = tasks.split("\n## ").next().unwrap();
    let questions = index.split("## Which function do I need?").nth(1).unwrap();
    for link in tasks.split("](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/").skip(1) {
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

// ---- README examples (made by docs/worker-notes/make_tests.py) ----

/// Read the fenced blocks of one README region as (language, lines without the list indent).
fn readme_blocks(id: &str) -> Vec<(String, Vec<String>)> {
    let readme = include_str!("../README.md");
    let region = if id.starts_with("quick_start") {
        readme.split("\n## Quick start\n").nth(1).unwrap().split("\n## ").next().unwrap()
    } else {
        let start = format!("\n### `{id}`\n");
        readme.split(start.as_str()).nth(1).unwrap().split("\n##").next().unwrap()
    };
    let mut blocks: Vec<(String, Vec<String>)> = Vec::new();
    let mut open = false;
    for line in region.lines() {
        let text = line.trim_start();
        if let Some(lang) = text.strip_prefix("```") {
            if open {
                open = false;
            } else {
                open = true;
                blocks.push((lang.to_string(), Vec::new()));
            }
        } else if open {
            let line = line.strip_prefix("  ").unwrap_or(line);
            blocks.last_mut().unwrap().1.push(line.to_string());
        }
    }
    blocks
}

/// Given one README example, when its test ran, then the code is the README code and the output is the README output.
fn check_example(id: &str, printed: &str) {
    let blocks = readme_blocks(id);
    let first = usize::from(id == "quick_start_error");
    let code_at = blocks.iter().enumerate().filter(|(_, b)| b.0 == "rust").nth(first).unwrap().0;
    let mut code = blocks[code_at].1.clone();
    if code[0].starts_with("fn main()") {
        code = code[1..code.len() - 1].iter().map(|l| l.strip_prefix("    ").unwrap_or(l).to_string()).collect();
        code.retain(|l| l != "Ok(())");
    }
    let tests = include_str!("doc_examples.rs");
    let begin = format!("// example-begin {id}\n");
    let end = format!("    // example-end {id}\n");
    let body = tests.split(begin.as_str()).nth(1).unwrap().split(end.as_str()).next().unwrap();
    let mut tested: Vec<String> = body.lines().map(|l| l.strip_prefix("    ").unwrap_or(l).to_string()).collect();
    tested.retain(|l| l != "Ok(())");
    let mut shown = code.clone();
    shown.retain(|l| l != "Ok(())");
    assert_eq!(tested.join("\n"), shown.join("\n"), "{id}: README code differs from its test");
    let expected = blocks[code_at + 1].1.join("\n");
    assert_eq!(blocks[code_at + 1].0, "text", "{id}: no output block");
    assert_eq!(printed.trim_end(), expected, "{id}: printed result differs from the README");
}

#[test]
fn readme_has_a_tested_example_for_every_function_section() {
    // Given the README function sections, when listing them, then each one has a tested example.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let mut count = 0;
    for line in readme.lines() {
        if let Some(name) = line.strip_prefix("### `").and_then(|l| l.strip_suffix('`')) {
            assert!(tests.contains(&format!("// example-begin {name}\n")), "no test for {name}");
            count += 1;
        }
    }
    assert!(count >= 49, "only {count} function sections");
}

#[test]
fn readme_example_counterflow_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin counterflow_effectiveness
    use ricemath_ht_hx::counterflow_effectiveness;
    let result = counterflow_effectiveness(1.0_f64, 0.5)?;
    println!("{result:?}");
    // example-end counterflow_effectiveness
    check_example("counterflow_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_parallel_flow_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin parallel_flow_effectiveness
    use ricemath_ht_hx::parallel_flow_effectiveness;
    let result = parallel_flow_effectiveness(1.0_f64, 0.5)?;
    println!("{result:?}");
    // example-end parallel_flow_effectiveness
    check_example("parallel_flow_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_phase_change_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin phase_change_effectiveness
    use ricemath_ht_hx::phase_change_effectiveness;
    let result = phase_change_effectiveness(2.0_f64)?;
    println!("{result:?}");
    // example-end phase_change_effectiveness
    check_example("phase_change_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_shell_tube_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin shell_tube_effectiveness
    use ricemath_ht_hx::shell_tube_effectiveness;
    let result = shell_tube_effectiveness(2.0_f64, 0.5, 2)?;
    println!("{result:?}");
    // example-end shell_tube_effectiveness
    check_example("shell_tube_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_crossflow_unmixed_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin crossflow_unmixed_effectiveness
    use ricemath_ht_hx::crossflow_unmixed_effectiveness;
    let result = crossflow_unmixed_effectiveness(2.0_f64, 0.5)?;
    println!("{result:?}");
    // example-end crossflow_unmixed_effectiveness
    check_example("crossflow_unmixed_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_crossflow_unmixed_effectiveness_approx() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin crossflow_unmixed_effectiveness_approx
    use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx;
    let result = crossflow_unmixed_effectiveness_approx(2.0_f64, 0.5)?;
    println!("{result:?}");
    // example-end crossflow_unmixed_effectiveness_approx
    check_example("crossflow_unmixed_effectiveness_approx", &printed);
    Ok(())
}

#[test]
fn readme_example_crossflow_cmax_mixed_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin crossflow_cmax_mixed_effectiveness
    use ricemath_ht_hx::crossflow_cmax_mixed_effectiveness;
    let result = crossflow_cmax_mixed_effectiveness(2.0_f64, 0.5)?;
    println!("{result:?}");
    // example-end crossflow_cmax_mixed_effectiveness
    check_example("crossflow_cmax_mixed_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_crossflow_cmin_mixed_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin crossflow_cmin_mixed_effectiveness
    use ricemath_ht_hx::crossflow_cmin_mixed_effectiveness;
    let result = crossflow_cmin_mixed_effectiveness(2.0_f64, 0.5)?;
    println!("{result:?}");
    // example-end crossflow_cmin_mixed_effectiveness
    check_example("crossflow_cmin_mixed_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_crossflow_both_mixed_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin crossflow_both_mixed_effectiveness
    use ricemath_ht_hx::crossflow_both_mixed_effectiveness;
    let result = crossflow_both_mixed_effectiveness(2.0_f64, 0.5)?;
    println!("{result:?}");
    // example-end crossflow_both_mixed_effectiveness
    check_example("crossflow_both_mixed_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_counterflow_ntu() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin counterflow_ntu
    use ricemath_ht_hx::counterflow_ntu;
    let result = counterflow_ntu(0.6_f64, 0.5)?;
    println!("{result:?}");
    // example-end counterflow_ntu
    check_example("counterflow_ntu", &printed);
    Ok(())
}

#[test]
fn readme_example_parallel_flow_ntu() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin parallel_flow_ntu
    use ricemath_ht_hx::parallel_flow_ntu;
    let result = parallel_flow_ntu(0.5_f64, 0.5)?;
    println!("{result:?}");
    // example-end parallel_flow_ntu
    check_example("parallel_flow_ntu", &printed);
    Ok(())
}

#[test]
fn readme_example_phase_change_ntu() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin phase_change_ntu
    use ricemath_ht_hx::phase_change_ntu;
    let result = phase_change_ntu(0.8_f64)?;
    println!("{result:?}");
    // example-end phase_change_ntu
    check_example("phase_change_ntu", &printed);
    Ok(())
}

#[test]
fn readme_example_shell_tube_ntu() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin shell_tube_ntu
    use ricemath_ht_hx::shell_tube_ntu;
    let result = shell_tube_ntu(0.6_f64, 0.5, 2)?;
    println!("{result:?}");
    // example-end shell_tube_ntu
    check_example("shell_tube_ntu", &printed);
    Ok(())
}

#[test]
fn readme_example_crossflow_unmixed_ntu() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin crossflow_unmixed_ntu
    use ricemath_ht_hx::crossflow_unmixed_ntu;
    let result = crossflow_unmixed_ntu(0.6_f64, 0.5)?;
    println!("{result:?}");
    // example-end crossflow_unmixed_ntu
    check_example("crossflow_unmixed_ntu", &printed);
    Ok(())
}

#[test]
fn readme_example_crossflow_cmax_mixed_ntu() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin crossflow_cmax_mixed_ntu
    use ricemath_ht_hx::crossflow_cmax_mixed_ntu;
    let result = crossflow_cmax_mixed_ntu(0.6_f64, 0.5)?;
    println!("{result:?}");
    // example-end crossflow_cmax_mixed_ntu
    check_example("crossflow_cmax_mixed_ntu", &printed);
    Ok(())
}

#[test]
fn readme_example_crossflow_cmin_mixed_ntu() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin crossflow_cmin_mixed_ntu
    use ricemath_ht_hx::crossflow_cmin_mixed_ntu;
    let result = crossflow_cmin_mixed_ntu(0.6_f64, 0.5)?;
    println!("{result:?}");
    // example-end crossflow_cmin_mixed_ntu
    check_example("crossflow_cmin_mixed_ntu", &printed);
    Ok(())
}

#[test]
fn readme_example_crossflow_both_mixed_ntu() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin crossflow_both_mixed_ntu
    use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_ntu;
    let result = crossflow_both_mixed_ntu(0.4_f64, 0.5)?;
    println!("{result:?}");
    // example-end crossflow_both_mixed_ntu
    check_example("crossflow_both_mixed_ntu", &printed);
    Ok(())
}

#[test]
fn readme_example_crossflow_both_mixed_peak() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin crossflow_both_mixed_peak
    use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_peak;
    let result = crossflow_both_mixed_peak(0.5_f64)?;
    println!("{result:?}");
    // example-end crossflow_both_mixed_peak
    check_example("crossflow_both_mixed_peak", &printed);
    Ok(())
}

#[test]
fn readme_example_series_counterflow_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin series_counterflow_effectiveness
    use ricemath_ht_hx::shell_tube::series_counterflow_effectiveness;
    let result = series_counterflow_effectiveness(0.5_f64, 0.8, 3)?;
    println!("{result:?}");
    // example-end series_counterflow_effectiveness
    check_example("series_counterflow_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_series_counterflow_unit_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin series_counterflow_unit_effectiveness
    use ricemath_ht_hx::shell_tube::series_counterflow_unit_effectiveness;
    let result = series_counterflow_unit_effectiveness(0.7_f64, 0.8, 3)?;
    println!("{result:?}");
    // example-end series_counterflow_unit_effectiveness
    check_example("series_counterflow_unit_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_series_parallel_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin series_parallel_effectiveness
    use ricemath_ht_hx::shell_tube::series_parallel_effectiveness;
    let result = series_parallel_effectiveness(0.5_f64, 0.8, 3)?;
    println!("{result:?}");
    // example-end series_parallel_effectiveness
    check_example("series_parallel_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_series_parallel_unit_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin series_parallel_unit_effectiveness
    use ricemath_ht_hx::shell_tube::series_parallel_unit_effectiveness;
    let result = series_parallel_unit_effectiveness(0.4_f64, 0.8, 3)?;
    println!("{result:?}");
    // example-end series_parallel_unit_effectiveness
    check_example("series_parallel_unit_effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_counterflow_temperatures_at() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin counterflow_temperatures_at
    use ricemath_ht_hx::flow::counterflow_temperatures_at;
    let result = counterflow_temperatures_at(100.0_f64, 20.0, 2.0, 4.0, 3.0, 0.5)?;
    println!("{result:?}");
    // example-end counterflow_temperatures_at
    check_example("counterflow_temperatures_at", &printed);
    Ok(())
}

#[test]
fn readme_example_parallel_flow_temperatures_at() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin parallel_flow_temperatures_at
    use ricemath_ht_hx::flow::parallel_flow_temperatures_at;
    let result = parallel_flow_temperatures_at(100.0_f64, 20.0, 2.0, 4.0, 3.0, 0.5)?;
    println!("{result:?}");
    // example-end parallel_flow_temperatures_at
    check_example("parallel_flow_temperatures_at", &printed);
    Ok(())
}

#[test]
fn readme_example_log_mean_temperature_difference() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin log_mean_temperature_difference
    use ricemath_ht_hx::log_mean_temperature_difference;
    let result = log_mean_temperature_difference(40.0_f64, 20.0)?;
    println!("{result:?}");
    // example-end log_mean_temperature_difference
    check_example("log_mean_temperature_difference", &printed);
    Ok(())
}

#[test]
fn readme_example_counterflow_lmtd() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin counterflow_lmtd
    use ricemath_ht_hx::counterflow_lmtd;
    let result = counterflow_lmtd(100.0_f64, 60.0, 20.0, 50.0)?;
    println!("{result:?}");
    // example-end counterflow_lmtd
    check_example("counterflow_lmtd", &printed);
    Ok(())
}

#[test]
fn readme_example_parallel_flow_lmtd() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin parallel_flow_lmtd
    use ricemath_ht_hx::parallel_flow_lmtd;
    let result = parallel_flow_lmtd(100.0_f64, 70.0, 20.0, 50.0)?;
    println!("{result:?}");
    // example-end parallel_flow_lmtd
    check_example("parallel_flow_lmtd", &printed);
    Ok(())
}

#[test]
fn readme_example_p_and_r() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin p_and_r
    use ricemath_ht_hx::lmtd::p_and_r;
    let result = p_and_r(20.0_f64, 50.0, 100.0, 70.0)?;
    println!("{result:?}");
    // example-end p_and_r
    check_example("p_and_r", &printed);
    Ok(())
}

#[test]
fn readme_example_mean_temperature_difference() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin mean_temperature_difference
    use ricemath_ht_hx::{Arrangement, lmtd::mean_temperature_difference};
    let result = mean_temperature_difference(Arrangement::Counterflow, 100.0_f64, 60.0, 20.0, 50.0)?;
    println!("{result:?}");
    // example-end mean_temperature_difference
    check_example("mean_temperature_difference", &printed);
    Ok(())
}

#[test]
fn readme_example_ua_from_temperatures() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin ua_from_temperatures
    use ricemath_ht_hx::{Arrangement, lmtd::ua_from_temperatures};
    let result = ua_from_temperatures(Arrangement::Counterflow, 100.0_f64, 60.0, 20.0, 50.0, 1200.0)?;
    println!("{result:?}");
    // example-end ua_from_temperatures
    check_example("ua_from_temperatures", &printed);
    Ok(())
}

#[test]
fn readme_example_shell_tube_correction_factor() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin shell_tube_correction_factor
    use ricemath_ht_hx::shell_tube_correction_factor;
    let result = shell_tube_correction_factor(0.4_f64, 0.8, 1)?;
    println!("{result:?}");
    // example-end shell_tube_correction_factor
    check_example("shell_tube_correction_factor", &printed);
    Ok(())
}

#[test]
fn readme_example_shell_tube_max_p() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin shell_tube_max_p
    use ricemath_ht_hx::shell_tube_max_p;
    let result = shell_tube_max_p(0.8_f64, 1)?;
    println!("{result:?}");
    // example-end shell_tube_max_p
    check_example("shell_tube_max_p", &printed);
    Ok(())
}

#[test]
fn readme_example_correction_factor() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin correction_factor
    use ricemath_ht_hx::{Arrangement, correction::correction_factor};
    let result = correction_factor(Arrangement::ShellTube { shell_passes: 1 }, 0.4_f64, 0.8)?;
    println!("{result:?}");
    // example-end correction_factor
    check_example("correction_factor", &printed);
    Ok(())
}

#[test]
fn readme_example_effectiveness() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin effectiveness
    use ricemath_ht_hx::{Arrangement, effectiveness};
    let result = effectiveness(Arrangement::Counterflow, 1.0_f64, 0.5)?;
    println!("{result:?}");
    // example-end effectiveness
    check_example("effectiveness", &printed);
    Ok(())
}

#[test]
fn readme_example_rate() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin rate
    use ricemath_ht_hx::{Arrangement, rate};
    let result = rate(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 2.0, 2.0)?;
    println!("{result:?}");
    // example-end rate
    check_example("rate", &printed);
    Ok(())
}

#[test]
fn readme_example_ntu() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin ntu
    use ricemath_ht_hx::{Arrangement, rating::ntu};
    let result = ntu(Arrangement::Counterflow, 0.6_f64, 0.5)?;
    println!("{result:?}");
    // example-end ntu
    check_example("ntu", &printed);
    Ok(())
}

#[test]
fn readme_example_size_ua() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin size_ua
    use ricemath_ht_hx::{Arrangement, rating::size_ua};
    let result = size_ua(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 4.0, 80.0)?;
    println!("{result:?}");
    // example-end size_ua
    check_example("size_ua", &printed);
    Ok(())
}

#[test]
fn readme_example_from_f64() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin from_f64
    use ricemath_ht_hx::Float;
    let result = <f32 as Float>::from_f64(0.1);
    println!("{result:?}");
    // example-end from_f64
    check_example("from_f64", &printed);
    Ok(())
}

#[test]
fn readme_example_to_f64() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin to_f64
    use ricemath_ht_hx::Float;
    let result = Float::to_f64(0.5_f32);
    println!("{result:?}");
    // example-end to_f64
    check_example("to_f64", &printed);
    Ok(())
}

#[test]
fn readme_example_abs() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin abs
    use ricemath_ht_hx::Float;
    let result = Float::abs(-2.5_f64);
    println!("{result:?}");
    // example-end abs
    check_example("abs", &printed);
    Ok(())
}

#[test]
fn readme_example_min() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin min
    use ricemath_ht_hx::Float;
    let result = Float::min(1.0_f64, 2.0);
    println!("{result:?}");
    // example-end min
    check_example("min", &printed);
    Ok(())
}

#[test]
fn readme_example_max() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin max
    use ricemath_ht_hx::Float;
    let result = Float::max(1.0_f64, 2.0);
    println!("{result:?}");
    // example-end max
    check_example("max", &printed);
    Ok(())
}

#[test]
fn readme_example_sqrt() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin sqrt
    use ricemath_ht_hx::Float;
    let result = Float::sqrt(2.0_f64);
    println!("{result:?}");
    // example-end sqrt
    check_example("sqrt", &printed);
    Ok(())
}

#[test]
fn readme_example_exp() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin exp
    use ricemath_ht_hx::Float;
    let result = Float::exp(1.0_f64);
    println!("{result:?}");
    // example-end exp
    check_example("exp", &printed);
    Ok(())
}

#[test]
fn readme_example_exp_m1() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin exp_m1
    use ricemath_ht_hx::Float;
    let result = Float::exp_m1(0.5_f64);
    println!("{result:?}");
    // example-end exp_m1
    check_example("exp_m1", &printed);
    Ok(())
}

#[test]
fn readme_example_ln() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin ln
    use ricemath_ht_hx::Float;
    let result = Float::ln(2.0_f64);
    println!("{result:?}");
    // example-end ln
    check_example("ln", &printed);
    Ok(())
}

#[test]
fn readme_example_ln_1p() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin ln_1p
    use ricemath_ht_hx::Float;
    let result = Float::ln_1p(0.5_f64);
    println!("{result:?}");
    // example-end ln_1p
    check_example("ln_1p", &printed);
    Ok(())
}

#[test]
fn readme_example_is_nan() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin is_nan
    use ricemath_ht_hx::Float;
    let result = Float::is_nan(f64::NAN);
    println!("{result:?}");
    // example-end is_nan
    check_example("is_nan", &printed);
    Ok(())
}

#[test]
fn readme_example_is_finite() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin is_finite
    use ricemath_ht_hx::Float;
    let result = Float::is_finite(f64::INFINITY);
    println!("{result:?}");
    // example-end is_finite
    check_example("is_finite", &printed);
    Ok(())
}

#[test]
fn readme_example_quick_start_result() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin quick_start_result
    use ricemath_ht_hx::{Arrangement, rate};
    // Inlets in degrees C; capacity rates and UA in W/K.
    let rated = rate(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 2.0, 2.0)?;
    println!("duty = {} W", rated.duty);
    println!("hot out = {} C, cold out = {} C", rated.t_hot_out, rated.t_cold_out);
    // example-end quick_start_result
    check_example("quick_start_result", &printed);
    Ok(())
}

#[test]
fn readme_example_quick_start_error() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin quick_start_error
    use ricemath_ht_hx::counterflow_effectiveness;
    // NTU must not be negative, so this call gives an error.
    match counterflow_effectiveness(-1.0_f64, 0.5) {
        Ok(eps) => println!("eps = {eps}"),
        Err(error) => println!("error: {error}"),
    }
    // example-end quick_start_error
    check_example("quick_start_error", &printed);
    Ok(())
}
