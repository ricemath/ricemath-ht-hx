Plan: Perl wrapper in perl/lib/Math/RiceMath/HtHx.pm calls the C `_propagate` exports (same as wasm/src/uncertain_call.rs) when an argument is a ref/record.
Plain path unchanged and first. Records: { value, std_dev }; last extra arg { correlation => [[..]] }.
Then: test perl/t/30-uncertain.t (Test2, project has no pytest), docs/perl.md section, CHANGELOG rows, perl/Changes.
