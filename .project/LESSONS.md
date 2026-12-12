# Lessons

- 001-rename-to-fluentim — scripts/check-privacy.sh rejects any tracked *.jsonl, so the pipeline's own tracked .project/build/verify-ledger.jsonl failed the project Verify at ship; task Verifies used CHECK_PRIVACY_SCOPE=generated and missed it — include the strict privacy check against a tree that tracks .project/ in a task Verify when a milestone touches scripts/check-privacy.sh
- 004-evaluation-baseline — peak resident memory (RSS) was planned inside the byte-identical report sections, but it varies run to run (8 threads, then 353/354 MiB at 1 thread from page cache) and blocked the build three times before the owner moved it to the measured latency section; plan any OS-measured quantity (RSS, timing) as a measured section exempt from repeat-identity from the start
