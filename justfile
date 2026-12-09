mod rust '.just/rust.just'
mod just '.just/just.just'
mod oxfmt '.just/oxfmt.just'
mod git '.just/git.just'
mod tools '.just/tools.just'
mod nushell '.just/nushell.just'

check:
    just just::fmt-check
    just oxfmt::fmt-check
    just rust::check

fix:
    just just::fmt-fix
    just oxfmt::fmt-fix
    just rust::fix

setup:
    direnv allow
    just git::hooks-setup

install:
    just rust::install

test:
    just rust::test
    just nushell::test

run BIN *ARGS='':
    sandbox cargo run --bin {{ BIN }} -- {{ ARGS }}

codegen:
    sandbox --env WOODPECKER_SERVER -- cargo run --bin codegen

check-api-version:
    sandbox --env WOODPECKER_SERVER -- \
        cargo run --bin woodpecker-settings -- --check-version

nix-build:
    nix build .#source --print-build-logs

[positional-arguments]
release +ARGS:
    nu scripts/release.nu "$@"
