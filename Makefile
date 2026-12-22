.PHONY: check test lint fmt run run-backend run-frontend

check:
	cargo check --workspace --all-targets

test:
	cargo test --workspace

lint:
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings

fmt:
	cargo fmt --all

run:
	$(MAKE) -j2 run-backend run-frontend

run-backend:
	cargo run -p backend

run-frontend:
	cd frontend && dx serve