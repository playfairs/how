build:
    cargo build

run *args:
    cargo run -- {{args}}

check:
    cargo check

fmt:
    cargo fmt

lint:
    cargo clippy -- -D warnings

test:
    cargo test

clean:
    cargo clean

watch:
    cargo watch -x check
