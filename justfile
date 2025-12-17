set dotenv-load := true

default: list

list:
    just --list

install_dev_tools:
    cargo install cargo-insta --locked --force
    cargo install cargo-outdated --locked --force
    cargo install taplo-cli --locked --force
    cargo install cargo-machete
    pip install -U pre-commit

build-uw-image-jz:
    docker build -t uwallet -f rgb-uwallet/Dockerfile .

check_deps:
    cargo machete
    cargo outdated -R

check:
    cargo fmt --check
    cargo check --all --all-targets
    cargo clippy --all-targets -- -D warnings

fmt-cargo:
    taplo fmt -c .taplo.conf

fix: fmt-cargo
    cargo fmt --all
    cargo clippy --fix --allow-staged --allow-dirty --all-targets -- -D warnings
    cargo check --all --all-targets
    pre-commit run --all-files

### Local Testing

new-keys:
   cargo run -p rgb-txman -- new
