//! Optional C uncertainty header: plain header untouched, frozen types, note text, packaging.
//! Scenarios: plain C ABI remains unchanged; shared types coexist; package and verify both headers.

use std::fs;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read(path: &str) -> String {
    fs::read_to_string(format!("{ROOT}/{path}")).expect(path)
}

#[test]
fn given_plain_header_when_read_then_it_has_no_uncertainty_declarations() {
    let plain = read("capi/include/ricemath_hx.h");
    for word in ["rm_measured", "note_text", "uncertain"] {
        assert!(!plain.contains(word), "plain header mentions {word}");
    }
    assert!(plain.contains("#define RM_HX_UNKNOWN_ERROR 6"));
}

#[test]
fn given_optional_header_when_read_then_guards_and_layouts_are_frozen() {
    let h = read("capi/include/ricemath_ht_hx_uncertain.h");
    assert!(h.contains("#include \"ricemath_hx.h\""));
    for (guard, def) in [
        (
            "RM_MEASURED_DEFINED",
            "typedef struct { double value, std_dev; } rm_measured;",
        ),
        (
            "RM_MEASURED_OUT_DEFINED",
            "typedef struct { double value, std_dev; int32_t note; } rm_measured_out;",
        ),
        (
            "RM_MEASURED_F32_DEFINED",
            "typedef struct { float value, std_dev; } rm_measured_f32;",
        ),
        (
            "RM_MEASURED_OUT_F32_DEFINED",
            "typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;",
        ),
    ] {
        assert!(h.contains(&format!("#ifndef {guard}\n#define {guard}\n{def}\n#endif")));
    }
    assert!(h.contains("const char *rm_ht_hx_note_text(int32_t note);"));
    assert!(h.contains("MUST inspect note"));
}

#[test]
fn given_release_workflow_when_read_then_it_packs_and_checks_both_headers() {
    let w = read(".github/workflows/c-release.yml");
    assert!(w.contains("LIB_HEADER_UNCERTAIN: ricemath_ht_hx_uncertain.h"));
    assert!(w.contains("capi/include/\"$LIB_HEADER_UNCERTAIN\""));
    assert!(w.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
}

#[test]
fn given_exports_when_header_read_then_each_propagate_function_is_declared_in_both_widths() {
    let h = read("capi/include/ricemath_ht_hx_uncertain.h");
    let lib = read("capi/src/uncertain.rs");
    let mut found = 0;
    for line in lib.lines().filter(|l| l.starts_with("prop!(")) {
        let names: Vec<&str> = line
            .split(", ")
            .filter(|t| t.starts_with("rm_hx_"))
            .collect();
        for n in names {
            assert!(h.contains(&format!("int32_t {n}(")), "{n} is not declared");
            found += 1;
        }
    }
    assert!(found >= 100, "found {found}");
}
