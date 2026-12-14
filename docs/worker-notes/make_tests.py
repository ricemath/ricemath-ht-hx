"""Write the README example tests at the end of tests/doc_examples.rs from target/gen/data.json."""
import json, pathlib, re
R = pathlib.Path('.')
data = json.load(open(R/'target/gen/data.json'))
p = R/'tests/doc_examples.rs'
src = p.read_text()
src = re.sub(r'#\[test\]\nfn readme_quick_start_block_1\(\).*?\n}\n\n', '', src, flags=re.S)
src = src.split('// ---- README examples (made by docs/worker-notes/make_tests.py) ----')[0].rstrip() + '\n\n'
head = '''// ---- README examples (made by docs/worker-notes/make_tests.py) ----

/// Read the fenced blocks of one README region as (language, lines without the list indent).
fn readme_blocks(id: &str) -> Vec<(String, Vec<String>)> {
    let readme = include_str!("../README.md");
    let region = if id.starts_with("quick_start") {
        readme.split("\\n## Quick start\\n").nth(1).unwrap().split("\\n## ").next().unwrap()
    } else {
        let start = format!("\\n### `{id}`\\n");
        readme.split(start.as_str()).nth(1).unwrap().split("\\n##").next().unwrap()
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
    let begin = format!("// example-begin {id}\\n");
    let end = format!("    // example-end {id}\\n");
    let body = tests.split(begin.as_str()).nth(1).unwrap().split(end.as_str()).next().unwrap();
    let mut tested: Vec<String> = body.lines().map(|l| l.strip_prefix("    ").unwrap_or(l).to_string()).collect();
    tested.retain(|l| l != "Ok(())");
    let mut shown = code.clone();
    shown.retain(|l| l != "Ok(())");
    assert_eq!(tested.join("\\n"), shown.join("\\n"), "{id}: README code differs from its test");
    let expected = blocks[code_at + 1].1.join("\\n");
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
            assert!(tests.contains(&format!("// example-begin {name}\\n")), "no test for {name}");
            count += 1;
        }
    }
    assert!(count >= 49, "only {count} function sections");
}
'''
out = head
for name, code in data['all']:
    if code.startswith('fn main()'):
        lines = [l for l in code.split('\n')[1:-1] if l.strip() != 'Ok(())']
        body = '\n'.join(l[4:] if l.startswith('    ') else l for l in lines)
    else:
        body = code
    body = '\n'.join(('    ' + l) if l else l for l in body.split('\n'))
    out += '''
#[test]
fn readme_example_%s() -> Result<(), ricemath_ht_hx::Error> {
    let mut printed = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write as _;
            writeln!(printed, $($t)*).unwrap();
        }};
    }
    // example-begin %s
%s
    // example-end %s
    check_example("%s", &printed);
    Ok(())
}
''' % (name, name, body, name, name)
p.write_text(src + out)
