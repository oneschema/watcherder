[![CI status on main branch](https://github.com/oneschema/watcherder/actions/workflows/tests.yml/badge.svg)](https://github.com/oneschema/watcherder/actions/workflows/tests.yml)

# Watcherder

Watcherder is a fork of [Watchexec](https://github.com/watchexec/watchexec). Its crates
and CLI use distinct names so you can use both projects side by side.

Software development often involves running the same commands over and over. Boring!

`watcherder` is a simple, standalone tool that watches a path and runs a command whenever it detects modifications.

Example use cases:

* Automatically run unit tests
* Run linters/syntax checkers
* Rebuild artifacts


## Features

* Simple invocation and use, does not require a cryptic command line involving `xargs`
* Runs on OS X, Linux, and Windows
* Monitors current directory and all subdirectories for changes
* Coalesces multiple filesystem events into one, for editors that use swap/backup files during saving
* Loads `.gitignore` and `.ignore` files
* Uses process groups to keep hold of forking programs
* Provides the paths that changed in environment variables or STDIN
* Does not require a language runtime, not tied to any particular language or ecosystem
* [And more!](./crates/cli/#features)


## Quick start

Watcherder defaults to WatchGoose. Put `watchgoose` on your `PATH` and run
`watchgoose start` before using it, or pass `--backend notify` to run without
the daemon.

Watch all JavaScript, CSS and HTML files in the current directory and all subdirectories for changes, running `npm run build` when a change is detected:

    $ watcherder -e js,css,html npm run build

Call/restart `python server.py` when any Python file in the current directory (and all subdirectories) changes:

    $ watcherder -r -e py -- python server.py

More usage examples: [in the CLI README](./crates/cli/#usage-examples)!

## Install

- From a checkout with Cargo: `cargo install --locked --path crates/cli`
- For release packages, see [distribution options](./doc/packages.md).

All options in detail: [in the CLI README](./crates/cli/#installation),
in the online help (`watcherder -h`, `watcherder --help`, or `watcherder --manual`),
and [in the manual page](./doc/watcherder.1.md).


## Augment

Watcherder pairs well with:

- [checkexec](https://github.com/kurtbuilds/checkexec): to run only when source files are newer than a target file
- [just](https://github.com/casey/just): a modern alternative to `make`
- [systemfd](https://github.com/mitsuhiko/systemfd): socket-passing in development

## Extend

- [watcherder library](./crates/lib/): to create more specialised watcherder-powered tools.
  - [watcherder-events](./crates/events/): event types for watcherder.
  - [watcherder-signals](./crates/signals/): signal types for watcherder.
  - [watcherder-supervisor](./crates/supervisor/): process lifecycle manager (the _exec_ part of watcherder).
- [clearscreen](https://github.com/watchexec/clearscreen): to clear the (terminal) screen on every platform.
- [process wrap](https://github.com/watchexec/process-wrap): to run commands in process groups.
- [ignore files](./crates/ignore-files/): to find, parse, and interpret ignore files.
- [project origins](./crates/project-origins/): to find the origin(s) directory of a project.
- [notify](https://github.com/notify-rs/notify): to respond to file modifications (third-party).

### Downstreams

Selected downstreams of upstream Watchexec and its associated crates:

- ~~[cargo watch](https://github.com/watchexec/cargo-watch): a specialised watcher for Rust/Cargo projects.~~
- [cargo lambda](https://github.com/cargo-lambda/cargo-lambda): a dev tool for Rust-powered AWS Lambda functions.
- [create-rust-app](https://create-rust-app.dev): a template for Rust+React web apps.
- [devenv.sh](https://github.com/cachix/devenv): a developer environment with nix-based declarative configs.
- [dotter](https://github.com/supercuber/dotter): a dotfile manager.
- [ghciwatch](https://github.com/mercurytechnologies/ghciwatch): a specialised watcher for Haskell projects.
- [tectonic](https://tectonic-typesetting.github.io/book/latest/): a TeX/LaTeX typesetting system.
