//! Repeated concurrent C calls must match a sequential run, including caller-owned details.
#[cfg(test)]
mod tests {
    use ricemath_ht_hx_capi::*;

    struct Row<'a> {
        function: &'a str,
        variant: &'a str,
        error: &'a str,
        args: Vec<f64>,
    }
    fn dirty() -> RmHxErrorDetail {
        RmHxErrorDetail {
            code: -1,
            set: 31,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn call(row: &Row<'_>) -> (i32, [u64; 3], RmHxErrorDetail) {
        let mut out = -123.0_f64;
        let mut rating = RmHxRating {
            duty: out,
            t_hot_out: out,
            t_cold_out: out,
        };
        let mut detail = dirty();
        let mut args = row.args.iter().copied();
        let a = args.next().unwrap();
        let b = args.next().unwrap();
        let code = match row.function {
            "counterflow_effectiveness" => {
                // SAFETY: out and detail are valid, aligned, disjoint and local to this call.
                unsafe { rm_hx_counterflow_effectiveness(a, b, &raw mut out, &raw mut detail) }
            }
            "crossflow_unmixed_ntu" => {
                // SAFETY: out and detail are valid, aligned, disjoint and local to this call.
                unsafe { rm_hx_crossflow_unmixed_ntu(a, b, &raw mut out, &raw mut detail) }
            }
            "shell_tube_correction_factor" => {
                let passes = row.variant.parse().unwrap();
                // SAFETY: out and detail are valid, aligned, disjoint and local to this call.
                unsafe {
                    rm_hx_shell_tube_correction_factor(a, b, passes, &raw mut out, &raw mut detail)
                }
            }
            "rate" => {
                let tag = row.variant.split('/').next().unwrap();
                let (arrangement, passes) = if let Some(n) = tag.strip_prefix("shell_tube_") {
                    (RM_HX_ARRANGEMENT_SHELL_TUBE, n.parse().unwrap())
                } else {
                    (
                        match tag {
                            "counterflow" => RM_HX_ARRANGEMENT_COUNTERFLOW,
                            "parallel_flow" => RM_HX_ARRANGEMENT_PARALLEL_FLOW,
                            "crossflow_unmixed" => RM_HX_ARRANGEMENT_CROSSFLOW_UNMIXED,
                            "crossflow_cmax_mixed" => RM_HX_ARRANGEMENT_CROSSFLOW_CMAX_MIXED,
                            "crossflow_cmin_mixed" => RM_HX_ARRANGEMENT_CROSSFLOW_CMIN_MIXED,
                            "crossflow_both_mixed" => RM_HX_ARRANGEMENT_CROSSFLOW_BOTH_MIXED,
                            _ => panic!("unknown arrangement"),
                        },
                        0,
                    )
                };
                let c_hot = args.next().unwrap();
                let c_cold = args.next().unwrap();
                let ua = args.next().unwrap();
                // SAFETY: rating and detail are valid, aligned, disjoint and local to this call.
                unsafe {
                    rm_hx_rate(
                        arrangement,
                        passes,
                        a,
                        b,
                        c_hot,
                        c_cold,
                        ua,
                        &raw mut rating,
                        &raw mut detail,
                    )
                }
            }
            _ => panic!("unknown function"),
        };
        let bits = if row.function == "rate" {
            [
                rating.duty.to_bits(),
                rating.t_hot_out.to_bits(),
                rating.t_cold_out.to_bits(),
            ]
        } else {
            [out.to_bits(); 3]
        };
        (code, bits, detail)
    }
    #[test]
    fn concurrent_replay() {
        let mut lines = include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name| columns.iter().position(|column| *column == name).unwrap();
        let functions = [
            "counterflow_effectiveness",
            "crossflow_unmixed_ntu",
            "shell_tube_correction_factor",
            "rate",
        ];
        let rows: Vec<_> = lines
            .filter_map(|line| {
                let fields: Vec<_> = line.split('\t').collect();
                let function = fields[col("function")];
                functions.contains(&function).then(|| Row {
                    function,
                    variant: fields[col("variant")],
                    error: fields[col("error")],
                    args: ["a1", "a2", "a3", "a4", "a5"]
                        .iter()
                        .map(|name| fields[col(name)])
                        .filter(|text| *text != "-")
                        .map(|text| text.parse().unwrap())
                        .collect(),
                })
            })
            .collect();
        let expected: Vec<_> = rows.iter().map(call).collect();
        for function in functions {
            assert!(
                rows.iter()
                    .any(|row| row.function == function && row.error == "-")
            );
            assert!(
                rows.iter()
                    .any(|row| row.function == function && row.error.starts_with("InvalidInput"))
            );
        }
        assert!(rows.iter().any(|row| row.error == "NoValue"));
        for (row, (code, _, detail)) in rows.iter().zip(&expected) {
            let kind = if row.error == "-" {
                0
            } else if row.error == "NoValue" {
                2
            } else {
                1
            };
            assert_eq!(rm_hx_error_kind(*code), kind);
            assert_eq!(detail.code, *code);
        }
        std::thread::scope(|scope| {
            for thread in 0..4 {
                let rows = &rows;
                let expected = &expected;
                scope.spawn(move || {
                    for _ in 0..3 {
                        for offset in 0..rows.len() {
                            let index = (offset + thread * rows.len() / 4) % rows.len();
                            let row = &rows[index];
                            assert_eq!(
                                call(row),
                                expected[index],
                                "thread={thread} row={index} {} {}",
                                row.function,
                                row.variant
                            );
                        }
                    }
                });
            }
        });
        println!(
            "concurrent_replay: {} rows, {} concurrent calls",
            rows.len(),
            rows.len() * 12
        );
    }
    #[test]
    fn static_string_pointers() {
        let version = rm_hx_version().addr();
        let names: Vec<_> = (0..=7)
            .map(|code| rm_hx_error_kind_name(code).addr())
            .collect();
        std::thread::scope(|scope| {
            for _ in 0..4 {
                let names = &names;
                scope.spawn(move || {
                    assert_eq!(rm_hx_version().addr(), version);
                    for (code, pointer) in (0..=7).zip(names) {
                        assert_eq!(rm_hx_error_kind_name(code).addr(), *pointer);
                    }
                });
            }
        });
    }
}
