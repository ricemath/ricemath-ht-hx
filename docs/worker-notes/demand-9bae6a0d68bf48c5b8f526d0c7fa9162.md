Plan: fix tests/packages_carry_licence_texts.rs (cfg unix), capi/tests/soname.rs (search lib paths, skip on musl/cross), build C lib in CI workflow. Test with focused cargo test only.
- edited licence test (cfg unix), soname.rs (candidates + skip), release-ci build-before-tests. next: focused cargo test
- committing; focused tests passed (soname 2/2, licence 5/5). gate not run (session rule).
