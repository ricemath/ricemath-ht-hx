//! Every public function of `src/` has a row in `docs/uncertainty-scope.md`.

use std::fs;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn public_names() -> Vec<String> {
    let mut names = Vec::new();
    for dir in ["src", "src/batch"] {
        for entry in fs::read_dir(format!("{ROOT}/{dir}")).unwrap() {
            let path = entry.unwrap().path();
            // The `_u` and `_propagate` forms belong to the row of their plain function.
            let uncertain = path
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("uncertain"));
            if path.extension().is_some_and(|x| x == "rs") && !uncertain {
                for line in fs::read_to_string(&path).unwrap().lines() {
                    if let Some(rest) = line.strip_prefix("pub fn ") {
                        names.push(rest.split(['<', '(']).next().unwrap().to_string());
                    }
                }
            }
        }
    }
    names
}

#[test]
fn each_public_function_is_in_the_scope_table_with_scope_or_reason() {
    // Given docs/uncertainty-scope.md, when it is compared with src/, then each function has a
    // row that says in scope or not in scope with a reason.
    let doc = fs::read_to_string(format!("{ROOT}/docs/uncertainty-scope.md")).unwrap();
    let names = public_names();
    assert!(names.len() >= 50, "{}", names.len());
    for name in names {
        let row = doc
            .lines()
            .find(|l| l.starts_with(&format!("| `{name}` |")))
            .unwrap_or_else(|| panic!("{name}: no row in docs/uncertainty-scope.md"));
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        assert!(
            cells[3] == "in scope" || (cells[3] == "not in scope" && !cells[4].is_empty()),
            "{name}: bad scope cell in {row}"
        );
    }
}
