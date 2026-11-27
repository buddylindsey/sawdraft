.PHONY: help run demo verify check-format fmt lint test test-headless build

help:
	@echo "make demo           Open the sample house"
	@echo "make run            Start a new project"
	@echo "make verify         Run the same checks as CI"
	@echo "make fmt            Format Rust code"
	@echo "make test           Run all-feature tests"
	@echo "make test-headless  Run tests without GUI dependencies"
	@echo "make build          Build the release executable"

run:
	cargo run --locked

demo:
	cargo run --locked -- --demo

# Keep the order explicit, including when the caller uses make -j.
# CI calls this target instead of maintaining a second list of checks.
verify:
	$(MAKE) --no-print-directory check-format
	$(MAKE) --no-print-directory lint
	$(MAKE) --no-print-directory test
	$(MAKE) --no-print-directory test-headless
	$(MAKE) --no-print-directory build

check-format:
	cargo fmt --all -- --check

fmt:
	cargo fmt --all

lint:
	cargo clippy --locked --all-targets --all-features -- -D warnings

test:
	cargo test --locked --all-features --no-fail-fast

test-headless:
	cargo test --locked --no-default-features

build:
	cargo build --locked --release
