Read the repository plan and rules, then reproduce the retained wasm coverage finding.
Keep the existing number-form implementation and correct only the stale coverage handling.
Run focused checks and required lint commands; leave the full gate to merge tests as instructed.
Reproduced all three obsolete wasm exceptions with the language coverage checker. Removed them and clarified that cztRatio carries integer inputs; next run coverage and wasm tests.
