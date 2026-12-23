default:
    @just --list

run *args:
    cargo run -- {{ args }}

build:
    cargo build

release:
    cargo build --release

test:
    cargo test

lint:
    cargo clippy --all-targets -- -D warnings

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

check: fmt-check lint
