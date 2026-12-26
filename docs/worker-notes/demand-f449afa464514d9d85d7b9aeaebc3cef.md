Plan: move text after the footer (---, copyright) to before '## Technical notes' or into it, on the 5 named pages.
Why: owner says footer must be last thing on each page; only <!-- --> may follow.
Check tools/check_pages.py and tests that fix section order via git grep.
- footer moved to end on 5 pages via /tmp/hxfix/move_footer.py; next: diff check, tools/check_pages.py, focused tests
- go test TestGoReadmeSectionsInOrder + TestDocs pass; check_pages exit 0. Committing.
