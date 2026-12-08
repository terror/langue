set dotenv-load

export EDITOR := 'nvim'

alias f := fmt
alias r := run
alias t := test

default:
  just --list

all: build test clippy fmt-check

[group: 'test']
bless:
  LANGUE_BLESS=1 cargo test --test integration accessors::current
  cargo insta test --workspace --all-targets --accept --unreferenced delete

[group: 'dev']
build:
  cargo build

[group: 'dev']
build-wasi:
  cargo build --package langue-wasi --target wasm32-wasip1 --release

[group: 'dev']
build-wasm:
  ./bin/build-wasm

[group: 'check']
check:
  cargo check

[group: 'check']
ci: test clippy forbid
  cargo fmt --all -- --check
  cargo update --locked --package langue

[group: 'check']
clippy:
  cargo clippy --all --all-targets

[group: 'format']
fmt:
  cargo fmt

[group: 'format']
fmt-check:
  cargo fmt --all -- --check

[group: 'test']
differential:
  cargo test --test integration differential -- --ignored --nocapture

[group: 'test']
eval *tasks:
  ./bin/eval {{ tasks }}

[group: 'check']
forbid:
  ./bin/forbid

[group: 'test']
[working-directory: 'fuzz']
fuzz target='check' *args:
  CC=clang CFLAGS='-fsanitize-coverage=inline-8bit-counters,pc-table,trace-cmp' \
    cargo +nightly fuzz run --sanitizer none {{ target }} {{ args }}

[group: 'dev']
install:
  cargo install -f langue

[group: 'test']
mutants *args:
  cargo mutants {{ args }}

[group: 'release']
publish:
  ./bin/publish

[group: 'dev']
run *args:
  cargo run {{ args }}

[group: 'check']
spec:
  npx --yes everystate specs/Server.tla

[group: 'test']
test:
  cargo test --all --all-targets

[group: 'test']
test-release-workflow:
  -git tag -d test-release
  -git push origin :test-release
  git tag test-release
  git push origin test-release

[group: 'web']
[working-directory: 'www']
web-build: build-wasm
  bun run build

[group: 'web']
[working-directory: 'www']
web-dev: build-wasm
  bun run dev

[group: 'web']
[working-directory: 'www']
web-fmt:
  bun run format

[group: 'web']
[working-directory: 'www']
web-install:
  bun install

[group: 'web']
[working-directory: 'www']
web-test:
  bun run test

[group: 'release']
update-changelog:
  echo >> CHANGELOG.md
  git log --pretty='format:- %s' >> CHANGELOG.md
