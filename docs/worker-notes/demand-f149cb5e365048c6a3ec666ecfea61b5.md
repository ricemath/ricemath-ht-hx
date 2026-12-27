I will inspect the wheel release workflow and existing licence tooling against the task packet.
I will preserve project path limits and avoid the full gate because this run limits focused validation.
I will implement staging and wheel verification, add regression coverage, then run focused checks.
The release staging, wheel checker, workflow guard, and Rust regression test already exist in the branch. I fixed the reported rustfmt drift; next I run focused checks for those paths.
