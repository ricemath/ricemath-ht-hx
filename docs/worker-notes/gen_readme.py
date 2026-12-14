"""Make the function sections of README.md from docs/pages/functions.md and the real outputs."""
import re, subprocess, sys, pathlib, os, json
R = pathlib.Path('.')
G = R / 'target/gen'
G.mkdir(parents=True, exist_ok=True)
fm = (R/'docs/pages/functions.md').read_text()
secs = re.findall(r'(?ms)^### (\w+)\n(.*?)(?=^#{1,3} |\Z)', fm)
def field(body, label):
    m = re.search(r'\*\*%s:\*\*\s*(.*?)(?=\n\n\*\*|\Z)' % re.escape(label), body, re.S)
    return m.group(1).strip() if m else ''
ROOT = set(re.findall(r'(\w+)', open('src/lib.rs').read().split('// Every public function')[1].split('/// The crate version')[0]))
MODS = {}
for f in pathlib.Path('src').glob('*.rs'):
    for n in re.findall(r'^pub fn (\w+)', f.read_text(), re.M): MODS[n] = f.stem
def sig(name):
    if name in MODS:
        t = (R/f'src/{MODS[name]}.rs').read_text()
        m = re.search(r'^pub fn %s<.*?\{' % name, t, re.M|re.S)
        return m.group(0)[:-1].strip().replace('crate::', '')
    t = (R/'src/float.rs').read_text().split('// IEEE')[0]
    m = re.search(r'^    (fn %s\(.*?;)' % name, t, re.M|re.S)
    return m.group(1)
def params(s):
    inner = s.split('(', 1)[1].rsplit(')', 1)[0]
    out = []; depth = 0; cur = ''
    for ch in inner:
        if ch in '<[{(': depth += 1
        if ch in '>]})': depth -= 1
        if ch == ',' and depth == 0:
            out.append(cur.strip()); cur = ''
        else:
            cur += ch
    if cur.strip(): out.append(cur.strip())
    return [tuple(x.split(':', 1)) if ':' in x else (x, 'Self') for x in out]
CALLS = {
'counterflow_effectiveness': 'counterflow_effectiveness(1.0, 0.5)',
'parallel_flow_effectiveness': 'parallel_flow_effectiveness(1.0, 0.5)',
'phase_change_effectiveness': 'phase_change_effectiveness(2.0)',
'shell_tube_effectiveness': 'shell_tube_effectiveness(2.0, 0.5, 2)',
'crossflow_unmixed_effectiveness': 'crossflow_unmixed_effectiveness(2.0, 0.5)',
'crossflow_unmixed_effectiveness_approx': 'crossflow_unmixed_effectiveness_approx(2.0, 0.5)',
'crossflow_cmax_mixed_effectiveness': 'crossflow_cmax_mixed_effectiveness(2.0, 0.5)',
'crossflow_cmin_mixed_effectiveness': 'crossflow_cmin_mixed_effectiveness(2.0, 0.5)',
'crossflow_both_mixed_effectiveness': 'crossflow_both_mixed_effectiveness(2.0, 0.5)',
'counterflow_ntu': 'counterflow_ntu(0.6, 0.5)',
'parallel_flow_ntu': 'parallel_flow_ntu(0.5, 0.5)',
'phase_change_ntu': 'phase_change_ntu(0.8)',
'shell_tube_ntu': 'shell_tube_ntu(0.6, 0.5, 2)',
'crossflow_unmixed_ntu': 'crossflow_unmixed_ntu(0.6, 0.5)',
'crossflow_cmax_mixed_ntu': 'crossflow_cmax_mixed_ntu(0.6, 0.5)',
'crossflow_cmin_mixed_ntu': 'crossflow_cmin_mixed_ntu(0.6, 0.5)',
'crossflow_both_mixed_ntu': 'crossflow_both_mixed_ntu(0.4, 0.5)',
'crossflow_both_mixed_peak': 'crossflow_both_mixed_peak(0.5)',
'series_counterflow_effectiveness': 'series_counterflow_effectiveness(0.5, 0.8, 3)',
'series_counterflow_unit_effectiveness': 'series_counterflow_unit_effectiveness(0.7, 0.8, 3)',
'series_parallel_effectiveness': 'series_parallel_effectiveness(0.5, 0.8, 3)',
'series_parallel_unit_effectiveness': 'series_parallel_unit_effectiveness(0.4, 0.8, 3)',
'counterflow_temperatures_at': 'counterflow_temperatures_at(100.0, 20.0, 2.0, 4.0, 3.0, 0.5)',
'parallel_flow_temperatures_at': 'parallel_flow_temperatures_at(100.0, 20.0, 2.0, 4.0, 3.0, 0.5)',
'log_mean_temperature_difference': 'log_mean_temperature_difference(40.0, 20.0)',
'counterflow_lmtd': 'counterflow_lmtd(100.0, 60.0, 20.0, 50.0)',
'parallel_flow_lmtd': 'parallel_flow_lmtd(100.0, 70.0, 20.0, 50.0)',
'p_and_r': 'p_and_r(20.0, 50.0, 100.0, 70.0)',
'mean_temperature_difference': 'mean_temperature_difference(Arrangement::Counterflow, 100.0, 60.0, 20.0, 50.0)',
'ua_from_temperatures': 'ua_from_temperatures(Arrangement::Counterflow, 100.0, 60.0, 20.0, 50.0, 1200.0)',
'shell_tube_correction_factor': 'shell_tube_correction_factor(0.4, 0.8, 1)',
'shell_tube_max_p': 'shell_tube_max_p(0.8, 1)',
'correction_factor': 'correction_factor(Arrangement::ShellTube { shell_passes: 1 }, 0.4, 0.8)',
'effectiveness': 'effectiveness(Arrangement::Counterflow, 1.0, 0.5)',
'rate': 'rate(Arrangement::Counterflow, 100.0, 20.0, 2.0, 2.0, 2.0)',
'ntu': 'ntu(Arrangement::Counterflow, 0.6, 0.5)',
'size_ua': 'size_ua(Arrangement::Counterflow, 100.0, 20.0, 2.0, 4.0, 80.0)',
'from_f64': '<f32 as Float>::from_f64(0.1)',
'to_f64': 'Float::to_f64(0.5_f32)',
'abs': 'Float::abs(-2.5_f64)', 'min': 'Float::min(1.0_f64, 2.0)', 'max': 'Float::max(1.0_f64, 2.0)',
'sqrt': 'Float::sqrt(2.0_f64)', 'exp': 'Float::exp(1.0_f64)', 'exp_m1': 'Float::exp_m1(0.5_f64)',
'ln': 'Float::ln(2.0_f64)', 'ln_1p': 'Float::ln_1p(0.5_f64)',
'is_nan': 'Float::is_nan(f64::NAN)', 'is_finite': 'Float::is_finite(f64::INFINITY)',
}
FLOATFN = {'from_f64', 'to_f64', 'abs', 'min', 'max', 'sqrt', 'exp', 'exp_m1', 'ln', 'ln_1p', 'is_nan', 'is_finite'}
def example(name):
    call = CALLS[name]
    if name in FLOATFN:
        return "use ricemath_ht_hx::Float;\nlet result = %s;\nprintln!(\"{result:?}\");" % call
    call = re.sub(r'(\d+\.\d+)', r'\1_f64', call, count=1)
    mod = MODS[name]
    arr = 'Arrangement' in call
    if name in ROOT:
        imp = ('use ricemath_ht_hx::{Arrangement, %s};' % name) if arr else ('use ricemath_ht_hx::%s;' % name)
    else:
        imp = ('use ricemath_ht_hx::{Arrangement, %s::%s};' % (mod, name)) if arr else ('use ricemath_ht_hx::%s::%s;' % (mod, name))
    return "%s\nlet result = %s?;\nprintln!(\"{result:?}\");" % (imp, call)
QS1 = '''fn main() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{Arrangement, rate};
    // Inlets in degrees C; capacity rates and UA in W/K.
    let rated = rate(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 2.0, 2.0)?;
    println!("duty = {} W", rated.duty);
    println!("hot out = {} C, cold out = {} C", rated.t_hot_out, rated.t_cold_out);
    Ok(())
}'''
QS2 = '''fn main() {
    use ricemath_ht_hx::counterflow_effectiveness;
    // NTU must not be negative, so this call gives an error.
    match counterflow_effectiveness(-1.0_f64, 0.5) {
        Ok(eps) => println!("eps = {eps}"),
        Err(error) => println!("error: {error}"),
    }
}'''
def body_of(code):
    if code.startswith('fn main()'):
        lines = [l for l in code.split('\n')[1:-1] if l.strip() != 'Ok(())']
        return '\n'.join(l[4:] if l.startswith('    ') else l for l in lines)
    return code
ALL = [(n, example(n)) for n, _ in secs] + [('quick_start_result', QS1), ('quick_start_error', QS2)]
prog = ['#![allow(unused_imports, unused_must_use)]']
mainl = ['fn main() {']
for n, code in ALL:
    prog.append('fn ex_%s() -> Result<(), ricemath_ht_hx::Error> {\n%s\nOk(())\n}' % (n, body_of(code)))
    mainl.append('    println!("@@%s"); ex_%s().unwrap();' % (n, n))
mainl.append('}')
(G/'ex.rs').write_text('\n'.join(prog + mainl) + '\n')
env = dict(os.environ, CARGO_TARGET_DIR=str(G/'tgt'))
subprocess.run(['nice', 'cargo', 'build', '--offline', '--locked', '-j2', '--lib'], env=env, check=True, capture_output=True)
r = subprocess.run(['rustc', '--edition', '2024', str(G/'ex.rs'), '-o', str(G/'ex'), '--extern', 'ricemath_ht_hx=%s/tgt/debug/libricemath_ht_hx.rlib' % G, '-L', 'dependency=%s/tgt/debug/build/libm/693e58ad33cd04e9/out' % G], capture_output=True, text=True)
if r.returncode:
    print(r.stderr[:3000]); sys.exit(1)
r = subprocess.run([str(G/'ex')], capture_output=True, text=True)
print(r.stderr[-1500:])
outs = {}; cur = None
for line in r.stdout.split('\n'):
    if line.startswith('@@'):
        cur = line[2:]; outs[cur] = []
    elif cur and line != '':
        outs[cur].append(line)
outs = {k: '\n'.join(v) for k, v in outs.items()}
if r.returncode:
    print('run failed after', list(outs)[-1]); sys.exit(1)
def utype(t):
    t = t.strip()
    return {'T': '`f32` or `f64`', 'Self': '`f32` or `f64`', 'u32': '`u32`', 'Arrangement': '`Arrangement`'}.get(t, '`%s`' % t)
arr_done = rat_done = False
sections = []
for name, body in secs:
    s = sig(name)
    ps = params(s)
    plain = field(body, 'In plain words')
    inputs = {}
    for line in field(body, 'Inputs').split('\n'):
        m = re.match(r'- `(\w+)`: (.*?)\.?$', line.strip())
        if m:
            parts = [p.strip() for p in m.group(2).split(';')]
            unit = parts[0]
            if unit.startswith('no unit'): unit = 'none'
            inputs[m.group(1)] = (unit, parts[1] if len(parts) > 1 else '', '; '.join(parts[2:]))
    rows = []
    for pn, pt in ps:
        pn = pn.strip()
        if pn in ('&self', 'self'): pt = 'Self'
        key = 'arrangement' if pn == 'a' else pn
        u, mean, lim = inputs.get(key, ('', '', ''))
        rows.append('| `%s` | %s | %s | %s | %s |' % (pn, utype(pt), u, mean, lim))
    table = '| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n' + '\n'.join(rows)
    res = field(body, 'Result')
    ret = s.split('->')[-1].strip().rstrip(';').strip() if '->' in s else '()'
    types = ''
    if 'Arrangement' in s and not arr_done:
        arr_done = True
        types += ('- **Type `Arrangement`:** an enum. The variants are `Counterflow`, `ParallelFlow`, '
                  '`ShellTube { shell_passes: u32 }` (N equal shells in counterflow series; `shell_passes` is at least 1), '
                  '`CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` and `CrossflowBothMixed`.\n')
    if 'Rating' in ret and not rat_done:
        rat_done = True
        types += ('- **Type `Rating<T>`:** a struct with three fields:\n'
                  '  - `duty` (`T`, W): the heat that the hot stream gives to the cold stream per second.\n'
                  '  - `t_hot_out` (`T`, same unit as the inputs): outlet temperature of the hot stream.\n'
                  '  - `t_cold_out` (`T`, same unit as the inputs): outlet temperature of the cold stream.\n')
    fails = field(body, 'It fails when')
    if fails.startswith('It returns no Error'):
        errs = '  - None. ' + fails
    else:
        first = fails.split('. ')[0].rstrip('.') + '.'
        rest = fails[len(first):].strip()
        errs = ('  - `Error::InvalidInput { name, reason }`: %s The field `name` names the input. Change that input to meet its limits in the table.\n'
                '  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.') % first
        if re.search(r'solver|step limit', fails):
            errs += '\n  - `Error::NoConvergence { reason }`: an iterative solver reached its step limit. Change the target or the inputs.'
        if rest: errs += '\n  - More detail: ' + rest
    code = example(name)
    ind = lambda t: '\n'.join(('  ' + l) if l else l for l in t.split('\n'))
    sections.append('### `%s`\n\n- **In plain words:** %s\n- **Call:**\n\n  ```rust\n  %s\n  ```\n\n- **Inputs:**\n\n%s\n\n%s- **Result:** `%s`. %s\n- **Errors:**\n%s\n- **Example:**\n\n  ```rust\n%s\n  ```\n\n  ```text\n%s\n  ```\n\n- **Method:** %s\n' % (
        name, plain, s, ind(table), types, ret, res, errs, ind(code), ind(outs[name]), field(body, 'Method')))
(G/'sections.md').write_text('\n'.join(sections))
json.dump({'outs': outs, 'all': ALL, 'names': [n for n, _ in secs]}, open(G/'data.json', 'w'))
print('ok', len(sections))
