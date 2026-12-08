Install langue with a package manager, or download a pre-built binary.

## Cargo

With [Rust and Cargo](https://www.rust-lang.org/tools/install) installed, run:

```sh
cargo install langue
```

Make sure Cargo's binary directory is on your `PATH`.

## Homebrew

With [Homebrew](https://brew.sh) installed, run:

```sh
brew install terror/tap/langue
```

## Pre-built binaries

Download the archive for your operating system and architecture from the
[releases page](https://github.com/terror/langue/releases). Binaries are available
for Linux, macOS, and Windows. Extract the archive and place the executable in a
directory on your `PATH`.

## Checking the installation

Check that it runs:

```sh
langue --help
```

## Using langue as a library

To use langue from Rust, add it as a dependency:

```sh
cargo add langue
```

See [Rust API](/docs/rust-api) for what the library provides.
