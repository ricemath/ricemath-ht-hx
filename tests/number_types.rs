//! Public number types compile and run from a small downstream Cargo project.

use core::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn downstream_project_uses_exact_numbers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let temp = std::env::temp_dir().join(format!("hx-number-types-{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir_all(temp.join("src")).unwrap();
    let mut manifest = format!(
        "[package]\nname = \"number-types-check\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[dependencies]\nricemath-ht-hx = {{ path = {root:?} }}\n"
    );
    let core = std::env::var_os("RICEMATH_CORE_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            let bundled = root.join("vendor/generated/num-core");
            bundled.is_dir().then_some(bundled)
        });
    if let Some(core) = core {
        writeln!(
            manifest,
            "\n[patch.crates-io]\nricemath-core = {{ path = {core:?} }}"
        )
        .unwrap();
    }
    fs::write(temp.join("Cargo.toml"), manifest).unwrap();
    fs::write(
        temp.join("src/main.rs"),
        r"use ricemath_ht_hx::{ExactNumber, Fraction};
fn main() {
    assert_eq!((1_i64, 3_i64).to_fraction(), Fraction::new(1, 3));
    assert_eq!(Fraction::new(1, 3).unwrap().to_fraction(), Some(Fraction::new(1, 3).unwrap()));
    assert_eq!((1_i64 << 53).to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(((1_i64 << 53) + 1).to_f64(), None);
}
",
    )
    .unwrap();
    let result = Command::new("cargo")
        .args(["test", "--offline"])
        .current_dir(&temp)
        .env("CARGO_TARGET_DIR", temp.join("target"))
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&temp);
    assert!(
        result.status.success(),
        "downstream project failed:\n{}",
        String::from_utf8_lossy(&result.stdout)
    );
}
