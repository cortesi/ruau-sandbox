# Ruau Sandbox

Ruau Sandbox is a playground for [Ruau](https://github.com/cortesi/ruau), a
pure Rust implementation of [Luau](https://github.com/luau-lang/luau). It runs
in a browser or as a desktop app, and it is also a worked example of how a
host embeds Ruau.

Click the screenshot to open the [live sandbox][live-sandbox].

[![Ruau Sandbox running the welcome example][sandbox-screenshot]][live-sandbox]

[live-sandbox]: https://cortesi.github.io/ruau-sandbox/
[sandbox-screenshot]: docs/images/readme-screenshot-img_0.jpg

## What it shows

- **Strict type checking as you type.** Each edit checks the project again.
  Errors are marked in the editor and listed in the Problems tab.
- **Types on hover.** Hover a name to see the type that the checker inferred.
- **A typed host module.** `canvas` is Rust code with a Luau declaration. A
  script draws with it, and the checker refuses a call that does not fit the
  declaration. The Host API tab shows the declarations.
- **Modules.** A project holds several modules. `require` loads one from
  another, and types flow across them.
- **A metered VM.** The host gives each run a gas budget and a memory budget.
  The Output tab shows what a run used, and the Gas tab shows the gas of each
  source line.
- **Bytecode.** The Bytecode tab lists what the compiler emits, at each
  optimization level.

The examples menu holds a short program for each of these.

## How it uses Ruau

`crates/ruau-sandbox` is the whole integration, without any UI code:

- `host.rs` builds a `ruau::surface::Surface` with the `json` and `canvas`
  host modules and the modules of the project.
- `canvas.rs` defines the `canvas` host module with `ruau::module::Builder`.
- `analysis.rs` checks the module graph and answers type queries.
- `run.rs` prepares the graph, runs it on a metered VM, and reads the gas
  profile.

`crates/ruau-sandbox-gui` is the [egui](https://github.com/emilk/egui)
frontend. The editor uses [egui-ruau](https://github.com/cortesi/egui-ruau)
for syntax colors and diagnostic marks.

## Run

```sh
cargo run
cargo run -- path/to/script.luau
```

## Build for the web

```sh
cargo xtask web setup
cargo xtask web build
cargo xtask web serve-dist 8000
```

The production bundle is written to `dist/`.

## Develop

```sh
ncode tidy
ncode test
edev smoke
```

`DEV.md` has the details. Regenerate the README screenshot with:

```sh
edev eval --out-dir docs/images scripts/readme-screenshot.luau
```
