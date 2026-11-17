# Ruau Sandbox

A playground for [Ruau](https://github.com/cortesi/ruau), a pure Rust
implementation of [Luau](https://github.com/luau-lang/luau). It runs in a
browser or as a desktop app. Its source shows how a host embeds Ruau.

[![Ruau Sandbox running the welcome example][sandbox-screenshot]][live-sandbox]

Open the [live sandbox][live-sandbox].

[live-sandbox]: https://cortesi.github.io/ruau-sandbox/
[sandbox-screenshot]: docs/images/readme-screenshot-img_0.png

## What it shows

- **Strict type checking as you type.** Each edit runs the checker. The editor
  marks errors, and the Problems tab lists them.
- **Types on hover.** Hover a name to see its inferred type.
- **A typed host module.** `canvas` is Rust code with a Luau declaration.
  Scripts draw and animate with it, and the checker rejects calls that do not
  match the declaration. The Host API tab shows the declarations.
- **Modules.** A project holds several modules. `require` loads one from
  another, and types flow between them.
- **A metered VM.** Each run has a gas budget and a memory budget. The Output
  tab shows what a run used, and the Gas tab shows the gas of each line.
- **Bytecode.** The Bytecode tab shows the compiler output at each
  optimization level.

The Examples menu has a short program for each.

## How it uses Ruau

`crates/ruau-sandbox` holds the whole integration, with no UI code:

- `host.rs` builds a `ruau::surface::Surface` with the `json` and `canvas`
  host modules and the modules of the project.
- `canvas.rs` defines the `canvas` module with `ruau::module::Builder`.
- `analysis.rs` checks the module graph and answers type queries.
- `run.rs` runs the graph on a metered VM, plays animation frames, and reads
  the gas profile.

`crates/ruau-sandbox-gui` is the [egui](https://github.com/emilk/egui)
frontend. Its editor uses [egui-ruau](https://github.com/cortesi/egui-ruau)
for syntax colors and diagnostic marks.

## Run

```sh
cargo run
cargo run -- path/to/script.luau
```

To build for the web, run the commands below. The bundle goes to `dist/`.

```sh
cargo xtask web setup
cargo xtask web build
cargo xtask web serve-dist 8000
```

`DEV.md` covers tests, smoke tests, and the README screenshot.
