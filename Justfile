set shell := ["bash", "-euo", "pipefail", "-c"]

default:
    @just --list

# Show all available recipes.
help:
    @just --list

# Install commit checks once per clone, preserving Git LFS hooks.
install-hooks:
    @gitleaks git --pre-commit --staged --help > /dev/null
    pre-commit install --install-hooks

# Check staged changes before committing.
check-hooks:
    pre-commit run

# Build the workspace.
build:
    cargo build

# Run the editor application.
run-editor:
    cargo run -p toki-editor

# Run the runtime application.
run-runtime:
    cargo run -p toki-runtime

# Run all workspace tests.
test:
    cargo test --workspace

# Format all Rust code.
fmt:
    cargo fmt --all

# Check formatting without changing files.
fmt-check:
    cargo fmt --all -- --check

# Run Clippy with warnings treated as errors.
clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# Check formatting and compile the workspace without linking tests.
quick: fmt-check
    cargo check --locked --workspace

# Lint and test simulation, formats and shared systems.
check-core:
    cargo clippy --locked -p toki-core --all-targets -- -D warnings
    cargo test --locked -p toki-core

# Lint and test editor services, project workflows and UI.
check-editor:
    cargo clippy --locked -p toki-editor --all-targets -- -D warnings
    cargo test --locked -p toki-editor

# Exercise all three showcase games and their project fixtures.
games:
    cargo test --locked -p toki-runtime --test starfall_ferry --test bellwake --test one_fare_short
    cargo test --locked -p toki-schemas --test example_projects

# Require an adapter for offscreen rendering and frame comparisons.
visual:
    TOKI_REQUIRE_GPU=1 cargo test --locked -p toki-render --test gpu_rendering -- --test-threads=1

# Compare two PNG screenshots at native size. Differences fail the recipe.
[positional-arguments]
compare-frames reference actual:
    @a=$(magick identify -format '%wx%h' "png:$1"); b=$(magick identify -format '%wx%h' "png:$2"); \
        test "$a" = "$b" || { echo "Screenshot dimensions differ ($a vs $b)" >&2; exit 1; }
    @result=0; magick compare -metric AE "png:$1" "png:$2" null: || result=$?; echo >&2; exit "$result"

# Check local tools, asset checkout, disk capacity and graphics availability.
doctor:
    python3 -B scripts/doctor.py

# Install cargo-llvm-cov.
install-llvm-cov:
    cargo install cargo-llvm-cov

# Install cargo-release.
install-cargo-release:
    cargo install cargo-release

# Install cargo-deny.
install-cargo-deny:
    cargo install cargo-deny

# Install cargo-about.
install-cargo-about:
    cargo install cargo-about

# Dry-run a workspace release (no publish, no push).
release-dry-run version:
    cargo release {{ version }} --workspace --no-publish

# Execute a workspace release commit/tag locally (no publish, no push).
release-execute version:
    cargo release {{ version }} --workspace --no-publish --execute

# Open coverage report for toki-core.
coverage-open:
    cargo llvm-cov -p toki-core --open

# Print workspace coverage summary.
coverage-summary:
    cargo llvm-cov --workspace --summary-only

# Print workspace coverage summary with all features enabled.
coverage:
    cargo llvm-cov --workspace --all-features --summary-only

# Generate workspace rustdoc with Mermaid support (public items only).
quality-docs:
    RUSTDOCFLAGS="--html-in-header docs/mermaid-header.html" cargo doc --locked --workspace --no-deps

# Install StrictDoc locally for the requirements site and editor.
install-strictdoc:
    python3 -m venv target/strictdoc
    target/strictdoc/bin/python -m pip install strictdoc==0.33.0

# Check requirement IDs, trace relationships, sources, tests and guide links offline.
check-requirements:
    python3 -B scripts/check_requirements.py

# Build the requirements and traceability views in target/requirements/html.
requirements: check-requirements
    PYTHONDONTWRITEBYTECODE=1 target/strictdoc/bin/strictdoc export --config docs/strictdoc_config.py --no-parallelization --output-dir target/requirements docs
    test -s target/requirements/html/index.html

# Edit the requirements locally at http://127.0.0.1:5111.
requirements-serve:
    PYTHONDONTWRITEBYTECODE=1 target/strictdoc/bin/strictdoc server --config docs/strictdoc_config.py --host 127.0.0.1 --port 5111 --watch --output-path target/requirements-server docs

# Verify third-party dependency licenses against deny policy.
quality-licenses-check:
    ./scripts/check-licenses.sh

# Generate third-party license inventory from dependency metadata.
quality-licenses-generate:
    ./scripts/generate-third-party-licenses.sh

# Important local checks before pushing.
important: build fmt-check clippy test

# Full workspace gate after focused checks.
llm: fmt-check clippy test

# Common local CI subset.
ci-local: important
