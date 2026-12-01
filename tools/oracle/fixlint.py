import pathlib

p = pathlib.Path("tools/oracle/gen_fixtures.py")
s = p.read_text()
s = s.replace("""                        s_fn = None
                    else:
                        s_fn = (lambda nn, cc, tag=tag: F.arrangement_eff_s(tag, nn, cc))""", """                        s_eff = None
                    else:
                        s_eff = (lambda nn, cc, tag=tag: F.arrangement_eff_s(tag, nn, cc))""")
s = s.replace('o_fn, s_fn, x_fn,\n                                 group=(fname', 'o_fn, s_eff, x_fn,\n                                 group=(fname')
s = s.replace("import mpmath as mp\nimport numpy as np\nimport scipy\n", "import mpmath as mp  # pyright: ignore[reportMissingImports]\nimport numpy as np  # pyright: ignore[reportMissingImports]\nimport scipy  # pyright: ignore[reportMissingImports]\n")
s = s.replace("lambda *a, tag=tag, field=field: F.rate(tag, *a)[field],", "lambda *a, tag=tag, field=field: (F.rate(tag, *a) or {})[field],")
s = s.replace("zip(vals, vals[1:])", "itertools.pairwise(vals)")
s = s.replace("import hashlib\nimport pathlib", "import hashlib\nimport itertools\nimport pathlib", 1)
s = s.replace('''    m = ["# sha256 of each fixture file and of the generator sources; rows = data rows (0 for a source file). "
         "Written by tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py."]''', '''    m = [
        "# sha256 of each fixture file and of the generator sources; rows = data rows (0 for a source file). "
        "Written by tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py."
    ]''')
p.write_text(s)
