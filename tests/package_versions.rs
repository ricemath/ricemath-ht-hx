//! Every package file has the version of the crate (Cargo.toml).

use std::fs;

fn version_in(text: &str, key: &str) -> String {
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with(key))
        .expect("version line");
    let value = line.split_once(['=', ':']).expect("separator").1;
    value.split('"').nth(1).expect("quoted version").to_string()
}

#[test]
fn packages_have_the_crate_version() {
    // The crates.io package holds only the crate: the other packages are not in it.
    if !std::path::Path::new("excel/package.json").exists()
        || !std::path::Path::new(".zenodo.json").exists()
    {
        return;
    }
    let crate_text = fs::read_to_string("Cargo.toml").unwrap();
    let want = version_in(&crate_text, "version");
    for (path, key) in [
        ("excel/package.json", "\"version\""),
        ("wasm/js/package.json", "\"version\""),
        ("capi/Cargo.toml", "version"),
        ("wasm/Cargo.toml", "version"),
        ("python/pyproject.toml", "version"),
        (".zenodo.json", "\"version\""),
    ] {
        let text = fs::read_to_string(path).unwrap();
        assert_eq!(version_in(&text, key), want, "{path}");
    }
}
