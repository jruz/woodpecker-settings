install:
    cargo install --path . --force

rust-build:
    cargo build --all-targets

rust-cargo-check:
    cargo check --all-targets

rust-check:
    just rust-cargo-check
    just rust-lint
    just rust-test

rust-check-allow:
    #!/usr/bin/env nu
    let matches = (rg '#\[allow\(' src --type rust | complete)
    if $matches.exit_code == 0 {
        print $matches.stdout
        error make {msg: "ERROR: #[allow(...)] is banned - refactor code to satisfy the linter"}
    }

rust-clippy *ARGS='':
    cargo clippy --all-targets {{ARGS}}

rust-clippy-fix *ARGS='':
    cargo clippy --fix --all-targets --allow-dirty {{ARGS}}

rust-fix:
    just rust-fmt-fix
    just rust-clippy-fix

rust-fmt *FILES='':
    cargo fmt --all -- --check {{FILES}}

rust-fmt-fix:
    cargo fmt --all

rust-lint:
    just rust-check-allow
    just rust-fmt
    just rust-clippy

rust-outdated:
    cargo outdated

rust-test *FILTER='':
    cargo nextest run --no-tests=pass {{FILTER}}

rust-upgrade:
    cargo upgrade --incompatible
    cargo update

check:
    just rust-fix
    just rust-check

codegen:
    cargo run --bin codegen

check-api-version:
    cargo run -- --check-version

# ---------------- RELEASE BUILDS

build-linux:
    rustup target add x86_64-unknown-linux-gnu
    cargo build --release --target x86_64-unknown-linux-gnu
    cp target/x86_64-unknown-linux-gnu/release/woodpecker-settings woodpecker-settings-linux-x86_64

build-macos:
    rustup target add x86_64-apple-darwin
    rustup target add aarch64-apple-darwin
    cargo zigbuild --release --target x86_64-apple-darwin
    cargo zigbuild --release --target aarch64-apple-darwin
    cp target/x86_64-apple-darwin/release/woodpecker-settings woodpecker-settings-macos-x86_64
    cp target/aarch64-apple-darwin/release/woodpecker-settings woodpecker-settings-macos-arm64

build-windows:
    rustup target add x86_64-pc-windows-msvc
    cargo xwin build --release --target x86_64-pc-windows-msvc
    cp target/x86_64-pc-windows-msvc/release/woodpecker-settings.exe woodpecker-settings-windows-x86_64.exe

# ---------------- CI WRAPPERS

ci-build-linux:
    #!/usr/bin/env nu
    (docker run
        --rm
        --volume $"(pwd):/work"
        --workdir /work
        127.0.0.1:5000/woodpecker-job:v0.0.15
        ^sh -c ". /entrypoint.sh && nix develop --command just build-linux")

ci-build-macos:
    #!/usr/bin/env nu
    (docker run
        --rm
        --volume $"(pwd):/work"
        --workdir /work
        ghcr.io/rust-cross/cargo-zigbuild
        ^sh -c "cargo install just && just build-macos")

ci-build-windows:
    #!/usr/bin/env nu
    (docker run
        --rm
        --volume $"(pwd):/work"
        --workdir /work
        ghcr.io/rust-cross/cargo-xwin
        ^sh -c "cargo install just && just build-windows")

ci-check:
    #!/usr/bin/env nu
    (docker run
        --rm
        --volume $"(pwd):/work"
        --workdir /work
        127.0.0.1:5000/woodpecker-job:v0.0.15
        ^sh -c ". /entrypoint.sh && nix develop --command just check")

# ---------------- RELEASE

release-upload tag:
    bun scripts/release-upload.ts {{ tag }}
