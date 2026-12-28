Plan: measure batch bench, rewrite x86 kernel with direct slice loads + vector validity mask, measure, keep or drop AVX2 per type, update docs.
kernel rewritten, f32/f64 ~4.5ns vs ~15 loop; now docs + tests
done: docs, readme, changelog, clippy clean; batch+doc_examples tests pass
