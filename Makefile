.DEFAULT_GOAL := check
.PHONY: setup lint test build check dist clean

setup:
	cargo fmt --version
	cargo clippy --version
	cargo fetch --locked

lint:
	python3 scripts/check_policy.py
	python3 scripts/check_docs.py
	cargo fmt --all --check
	cargo clippy --locked --workspace --all-targets -- -D warnings

build:
	cargo build --workspace --release --locked

test:
	cargo test --workspace --locked

check:
	$(MAKE) lint
	$(MAKE) build
	$(MAKE) test

dist:
	$(MAKE) check
	mkdir -p dist
	cp target/release/fbrew dist/
	cp LICENSE dist/

clean:
	rm -rf dist target
