# Developer Guide

## Native app

```sh
cargo run
cargo run -- path/to/script.luau
```

To expose the eguidev runtime:

```sh
cargo run -p ruau-sandbox-gui --features devtools -- --dev-mcp
```

## Web

One-time setup:

```sh
cargo xtask web setup
```

Development server:

```sh
cargo xtask web serve
```

Production bundle, written to `dist/`:

```sh
cargo xtask web build
cargo xtask web serve-dist 8000
```

## Examples

Each example is a directory of Luau modules under
`crates/ruau-sandbox/programs/`, listed in `crates/ruau-sandbox/src/examples.rs`.
The entry module is `main.luau`. A test checks each example against its
`Expectation`: it runs, it has check errors, or it ends with a runtime error.

## Quality

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace
edev smoke
```

`edev smoke` runs the scripts in `smoketest/` against the native app. Each
script starts from a fixture: `sandbox.default`, `sandbox.error`, or
`example.<slug>` for an example.

## Gallery

`edev gallery` captures the screens of the app from the scripts in
`smoketest/gallery/`, and publishes them to `gallery/index.html`. Run it after
a change to the UI or to an example that a page shows, and review the pages
that it marks as changed. `edev smoke` runs the same pages as checks.

```sh
edev gallery
```

A run also writes the `readme` page to
`docs/images/readme-screenshot-img_0.png`, the screenshot at the top of the
README. The README of Ruau shows the same file from the `main` branch of this
repository, so keep its path.

## Dependencies

During development, `ruau`, `egui-ruau`, and `eguidev` come from local
checkouts beside this repository. `Cargo.toml` names each path once. A release
replaces the paths with versions from crates.io.
