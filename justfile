install:
    cargo install --path . --force

check:
    just rust-check
    just woodpecker-lint

test:
    just rust-test

run BIN *ARGS='':
    just rust-run {{BIN}} {{ARGS}}

fix:
    just rust-fix

# ─────────────────────────────── rust ───────────────────────────────

rust-build:
    cargo build --all-targets

rust-cargo-check:
    cargo check --all-targets

rust-check:
    just rust-cargo-check
    just rust-fmt-check
    just rust-clippy-check

rust-clippy-check *ARGS='':
    cargo clippy --all-targets {{ARGS}}

rust-clippy-fix *ARGS='':
    cargo clippy \
        --fix \
        --all-targets \
        --allow-dirty \
        {{ARGS}}

rust-fix:
    just rust-fmt-fix
    just rust-clippy-fix

rust-fmt-check:
    cargo fmt --all -- --check

rust-fmt-fix:
    cargo fmt --all

rust-outdated:
    cargo outdated

rust-test *FILTER='':
    cargo nextest run \
        --no-tests=pass \
        {{FILTER}}

rust-run BIN *ARGS='':
    cargo run --bin {{BIN}} -- {{ARGS}}

rust-upgrade:
    cargo upgrade --incompatible
    cargo update

woodpecker-lint:
    woodpecker-cli lint

codegen:
    cargo run --bin codegen

check-api-version:
    cargo run -- --check-version

# ─────────────────────────────── release ───────────────────────────────

nix-build:
    nix build --print-build-logs

release-build-linux:
    scripts/release-build.sh unknown-linux-gnu x86_64
    scripts/release-build.sh unknown-linux-gnu aarch64

release-build-macos:
    scripts/release-build.sh apple-darwin x86_64
    scripts/release-build.sh apple-darwin aarch64

release-upload TAG:
    bun scripts/release-upload.ts {{ TAG }}

release-delete TAG:
    bun scripts/release-delete.ts {{ TAG }}
