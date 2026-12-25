//! Checks the canonical explanations without a Markdown renderer or network access.

mod tool_present;
use std::fs;
use std::path::Path;
use tool_present::tool_present;

// The source package omits repository documentation and tools.
fn repository_checkout() -> bool {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/check_pages.py")
        .is_file()
}

fn page() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/functions.md"))
        .unwrap()
}

fn paragraph<'a>(body: &'a str, label: &str) -> &'a str {
    body.split_once(label)
        .unwrap_or_else(|| panic!("missing {label}"))
        .1
        .trim_start()
        .split("\n\n")
        .next()
        .unwrap()
}

#[test]
fn explain_each_computation_and_connect_related_functions() {
    if !repository_checkout() {
        return;
    }
    // Given every function, when read in order, then explanations precede the inputs.
    let source = page();
    let names: Vec<_> = source
        .split("\n### ")
        .skip(1)
        .map(|body| body.lines().next().unwrap())
        .collect();
    assert_ne!(names.len(), 0);
    for body in source.split("\n### ").skip(1) {
        let name = body.lines().next().unwrap();
        let labels = [
            "**In plain words:**",
            "**More detail:**",
            "**How it fits:**",
            "**Inputs:**",
            "**Result:**",
            "**It fails when:**",
            "**Method:**",
        ];
        let positions: Vec<_> = labels
            .iter()
            .map(|label| {
                body.find(label)
                    .unwrap_or_else(|| panic!("{name}: {label}"))
            })
            .collect();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{name}");
        for (label, minimum, maximum) in [("**More detail:**", 2, 6), ("**How it fits:**", 1, 3)] {
            let text = paragraph(body, label);
            let count = text.matches(". ").count() + usize::from(text.ends_with('.'));
            assert!(
                (minimum..=maximum).contains(&count),
                "{name}: {label}: {count}"
            );
        }
        assert!(paragraph(body, "**More detail:**").contains("https://en.wikipedia.org/wiki/"));
        let related = paragraph(body, "**How it fits:**");
        let targets: Vec<_> = related
            .split("](#")
            .skip(1)
            .map(|tail| tail.split(')').next().unwrap())
            .collect();
        assert!(!targets.is_empty(), "{name}: missing related function");
        for target in targets {
            assert!(
                target != name && names.contains(&target),
                "{name}: {target}"
            );
        }
    }
}

#[test]
fn accessible_referenced_drawings_are_safe_and_legible() {
    if !tool_present("python3", "--version") {
        return;
    }
    if !repository_checkout() {
        return;
    }
    // Given referenced drawings, when parsed as XML, then accessibility and safety hold.
    let script = r"
from pathlib import Path
import re
import xml.etree.ElementTree as ET
page = Path('docs/pages/functions.md').read_text()
images = re.findall(r'!\[([^\]]+)\]\((\.\./images/[^)]+\.svg)\)', page)
assert 1 <= len(images) <= 4
for alt, link in images:
    assert len(alt.split()) >= 5
    path = Path('docs/pages') / link
    assert path.stat().st_size <= 40 * 1024
    root = ET.parse(path).getroot()
    ns = {'s': 'http://www.w3.org/2000/svg'}
    assert root.find('s:title', ns).text
    assert root.find('s:desc', ns).text
    assert 'illustration, not to scale' in ''.join(root.itertext())
    assert root.attrib.get('role') == 'img'
    for node in root.iter():
        tag = node.tag.rsplit('}', 1)[-1]
        assert tag in {'svg', 'title', 'desc', 'rect', 'path', 'text', 'g', 'line', 'polygon'}
        for key, value in node.attrib.items():
            assert not key.lower().startswith('on')
            assert 'href' not in key and 'url(' not in value and '@' not in value
        if tag == 'text':
            assert float(node.attrib['font-size']) >= 12
    assert root.find('s:rect', ns).attrib['fill'] == '#ffffff'
print('SVG XML, accessibility, size and safety: passed')
";
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn terminology_has_visible_definitions_and_english_links() {
    if !repository_checkout() {
        return;
    }
    // Given hover definitions, when hover is unavailable, then visible terms still remain.
    let source = page();
    let glossary = source
        .split("## Words to know\n")
        .nth(1)
        .unwrap()
        .split("\n## ")
        .next()
        .unwrap();
    for term in [
        "Poisson",
        "bracket",
        "cancellation",
        "Matrix exponential",
        "TEMA",
        "NaN",
    ] {
        assert!(glossary.contains(term), "missing glossary entry: {term}");
    }
    for tail in source.split("<abbr ").skip(1) {
        let (attributes, visible) = tail.split_once('>').unwrap();
        assert!(attributes.contains("title=\""));
        assert_ne!(visible.split("</abbr>").next().unwrap().trim(), "");
    }
    for tail in source.split("https://en.wikipedia.org/").skip(1) {
        assert!(tail.starts_with("wiki/"));
    }
}

#[test]
#[ignore = "requires network access; run explicitly when checking Wikipedia destinations"]
fn wikipedia_destinations_resolve_to_english_articles() {
    if !tool_present("python3", "--version") {
        return;
    }
    if !repository_checkout() {
        return;
    }
    // Given the page links, when fetched, then each resolves to an English article with HTTP 200.
    let script = r"
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
import urllib.parse
import urllib.request
page = Path('docs/pages/functions.md').read_text()
links = sorted(set(re.findall(r'\]\((https://en.wikipedia.org/wiki/(?:[^()\s]|\([^()]*\))*)\)', page)))
assert links

def check(url):
    request = urllib.request.Request(url, headers={'User-Agent': 'DocumentationLinkCheck/1.0'})
    try:
        with urllib.request.urlopen(request, timeout=120) as response:
            final = urllib.parse.urlsplit(response.url)
            assert response.status == 200, (url, response.status)
            assert final.hostname == 'en.wikipedia.org', (url, response.url)
            assert final.path.startswith('/wiki/'), (url, response.url)
            assert ':' not in urllib.parse.unquote(final.path[len('/wiki/'):]), response.url
            return None
    except Exception as error:
        return f'{url}: {error}'
with ThreadPoolExecutor(max_workers=12) as pool:
    faults = [fault for fault in pool.map(check, links) if fault]
assert not faults, '\n'.join(faults)
print(f'Wikipedia destinations: {len(links)} English articles returned HTTP 200')
";
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    println!("{}", String::from_utf8_lossy(&output.stdout));
}
