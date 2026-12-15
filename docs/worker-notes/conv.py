import re
t = open('README.md').read().split('\n')
out = []
for l in t:
    if l.startswith('| Function | Returns'):
        continue
    if l.startswith('| [`'):
        c = [x.strip() for x in l.strip('|').split(' | ')]
        assert len(c) == 4, l
        m = re.match(r'\[`(\w+)`\]\((#\w+)\)', c[0])
        s = f"- [`{m[1]}`]({m[2]}): returns {c[1]}"
        if c[2]:
            s += f"; inputs {c[2]}"
        s += "."
        if c[3] and c[3] != '-':
            s += " " + c[3]
        out.append(s)
        continue
    out.append(l)
s = '\n'.join(out)


def sub(s, pairs):
    for a, b in pairs:
        assert a in s, a
        s = s.replace(a, b)
    return s


s = sub(s, [
    ("use ricemath_ht_hx::{counterflow_effectiveness, rate, Arrangement, Error};",
     "use ricemath_ht_hx::{\n    counterflow_effectiveness, rate, Arrangement, Error,\n};"),
    ('    let rated = rate(Arrangement::Counterflow, 100.0, 20.0, 2.0, 2.0, 2.0)?;\n',
     '    let rated = rate(\n        Arrangement::Counterflow,\n        100.0,\n        20.0,\n        2.0,\n        2.0,\n        2.0,\n    )?;\n'),
    ('    println!("hot out {}, cold out {}", rated.t_hot_out, rated.t_cold_out);\n',
     '    println!(\n        "hot out {}, cold out {}",\n        rated.t_hot_out,\n        rated.t_cold_out,\n    );\n'),
    ('        Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),\n',
     '        Err(Error::InvalidInput { name, reason }) => {\n            println!("bad {name}: {reason}")\n        }\n')])
open('README.md', 'w').write(s)
p = 'tests/doc_examples.rs'
s = open(p).read()
s = sub(s, [
    ('        let rated = rate(Arrangement::Counterflow, 100.0, 20.0, 2.0, 2.0, 2.0)?;\n        println!("duty {} W", rated.duty);\n        println!("hot out {}, cold out {}", rated.t_hot_out, rated.t_cold_out);\n',
     '        let rated = rate(\n            Arrangement::Counterflow,\n            100.0,\n            20.0,\n            2.0,\n            2.0,\n            2.0,\n        )?;\n        println!("duty {} W", rated.duty);\n        println!(\n            "hot out {}, cold out {}",\n            rated.t_hot_out,\n            rated.t_cold_out,\n        );\n'),
    ('            Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),\n',
     '            Err(Error::InvalidInput { name, reason }) => {\n                println!("bad {name}: {reason}")\n            }\n'),
    ('    assert!(readme.contains("| Function | Returns (units) | Main inputs (units) | Note |"));\n',
     '    assert!(readme.contains("Index of the functions at the crate root:"));\n'),
    ('readme.contains(&format!("| [`{name}`](#{name}) |"))',
     'readme.contains(&format!("- [`{name}`](#{name}): returns "))')])
open(p, 'w').write(s)
