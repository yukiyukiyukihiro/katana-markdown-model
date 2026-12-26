# Build the development-only manual harness
harness-check:
    exec python3 scripts/manual-harness/run.py check

# Open the development-only manual harness for release-before inspection
[positional-arguments]
harness-up *args:
    exec python3 scripts/manual-harness/run.py run "$@"

# Automatically exercise concurrent, failed, and interrupted harness runs.
harness-contract-check:
    python3 scripts/test_cargo_scope.py -q
    bash scripts/manual-harness/test-contract.sh
