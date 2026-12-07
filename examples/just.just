# tasks for a small rust project

set shell := ['bash', '-cu']
set positional-arguments

import? 'local.just'
mod deploy 'deploy.just'

export RUST_LOG := 'info'
version := `git describe --tags`
target := 'target' / 'release'
greeting := if os() == 'macos' { 'hi mac' } else { "hi " + os() }

alias b := build

[private]
default:
  @just --list

build profile='debug': (check profile) && test
  cargo build --profile {{ profile }}

check profile:
  cargo clippy

  cargo fmt --check

[no-cd, linux]
@test +args='': build
  cargo test {{ args }}

publish $TOKEN *flags: build test
  #!/usr/bin/env bash
  echo "publishing {{ version }} to {{ target }}"
