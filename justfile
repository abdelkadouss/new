set shell := ["pkgx", "+nushell.sh", "nu@0.107.0", "-c"]

_default:
    @just --list

dev-build:
    docker build -t rust-cli:dev -f Dockerfile.dev .

dev:
    #!/usr/bin/env nu
    (
      docker run -it --rm
      -v (pwd)/src:/app/src          # Mount your source code
      -v (pwd)/Cargo.toml:/app/Cargo.toml
      -v (pwd)/Cargo.lock:/app/Cargo.lock
      -v (pwd)/examples/dev:/examples
      rust-cli:dev                          # Use the dev image
    )

run:
    cargo run

build:
    cargo build --release

test:
    cargo test

clean:
    cargo clean

fmt:
    cargo fmt
