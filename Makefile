.PHONY: all build test fmt fmt-check lint clean

all: test

build:
	cargo build --locked --target wasm32v1-none --release

test: build
	cargo test --locked

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

lint:
	cargo clippy --locked --all-targets -- -A clippy::all -D clippy::correctness

clean:
	cargo clean
