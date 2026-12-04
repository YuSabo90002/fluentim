# Lessons

- 001-rename-to-fluentim — scripts/check-privacy.sh rejects any tracked *.jsonl, so the pipeline's own tracked .project/build/verify-ledger.jsonl failed the project Verify at ship; task Verifies used CHECK_PRIVACY_SCOPE=generated and missed it — include the strict privacy check against a tree that tracks .project/ in a task Verify when a milestone touches scripts/check-privacy.sh
