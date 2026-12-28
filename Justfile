# Ferrous Quant Task Runner
# Requires: just (dnf install just / cargo install just) and cargo

# Default: show help
_default:
    @just --list

# Build the entire workspace
build:
    cargo build --workspace

# Build release binaries
build-release:
    cargo build --workspace --release

# Run all committed tests
test:
    cargo test --workspace

# Run tests with coverage (requires cargo-llvm-cov)
coverage:
    #!/usr/bin/env bash
    set -euo pipefail
    if ! cargo llvm-cov --version >/dev/null 2>&1; then
        echo "cargo-llvm-cov is not installed. Install with: cargo install cargo-llvm-cov" >&2
        exit 1
    fi
    cargo llvm-cov --workspace --html

# Run benchmarks (runs 0 criterion benchmarks until benches/ targets are added)
bench:
    cargo bench --workspace

# E2E tests placeholder (no e2e Cargo feature or e2e tests committed yet)
e2e:
    @echo "No e2e tests or 'e2e' Cargo feature are committed yet. Run 'just test' for the full committed suite."

# Check formatting and linting (strict: warnings denied)
check:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings

# Fix formatting and apply clippy suggestions
fix:
    cargo fmt --all
    cargo clippy --workspace --all-targets --all-features --fix --allow-dirty

# Generate documentation (headless-safe: no --open)
docs:
    cargo doc --workspace --no-deps

# Clean build artifacts
clean:
    cargo clean

# Compose file and Dockerfile paths (override via COMPOSE_FILE / DOCKERFILE env vars)
compose_file := env_var_or_default("COMPOSE_FILE", "deploy/compose.yml")
dockerfile := env_var_or_default("DOCKERFILE", "deploy/Dockerfile")

# Start local infrastructure with Podman
podman-up:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ ! -f "{{compose_file}}" ]; then
        echo "Compose file not found: {{compose_file}}" >&2
        echo "deploy/compose.yml is not committed yet. Set COMPOSE_FILE=/path/to/compose.yml to use an existing file." >&2
        exit 1
    fi
    podman-compose -f "{{compose_file}}" up -d

# Stop local infrastructure
podman-down:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ ! -f "{{compose_file}}" ]; then
        echo "Compose file not found: {{compose_file}} (nothing to stop)" >&2
        exit 1
    fi
    podman-compose -f "{{compose_file}}" down

# View logs
podman-logs:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ ! -f "{{compose_file}}" ]; then
        echo "Compose file not found: {{compose_file}}" >&2
        exit 1
    fi
    podman-compose -f "{{compose_file}}" logs -f

# Build Docker image with Podman
podman-build:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ ! -f "{{dockerfile}}" ]; then
        echo "Dockerfile not found: {{dockerfile}}" >&2
        echo "deploy/Dockerfile is not committed yet. Set DOCKERFILE=/path/to/Dockerfile to use an existing file." >&2
        exit 1
    fi
    podman build -f "{{dockerfile}}" -t ferrous-quant:latest .

# Run the CLI in a container
podman-run-cli *args:
    podman run --rm -it ferrous-quant:latest {{args}}

# Run a book chapter (1-6 or full binary name, e.g. `just book-chapter 1`)
book-chapter chapter:
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{chapter}}" in
        1) bin="ch01_design_patterns" ;;
        2) bin="ch02_market_data" ;;
        3) bin="ch03_technical_indicators" ;;
        4) bin="ch04_backtesting" ;;
        5) bin="ch05_risk_management" ;;
        6) bin="ch06_ibkr_integration" ;;
        ch0[1-6]_*) bin="{{chapter}}" ;;
        *) echo "Unknown chapter '{{chapter}}'. Use 1-6 or a ch0N_* binary name from crates/quant-book/src/." >&2; exit 1 ;;
    esac
    cargo run -q -p quant-book --bin "$bin"
