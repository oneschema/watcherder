# Watcherder CLI

A simple standalone tool that watches a path and runs a command whenever it detects modifications.

Example use cases:

* Automatically run unit tests
* Run linters/syntax checkers

## Features

* Simple invocation and use
* Runs on Linux, Mac, Windows, and more
* Monitors current directory and all subdirectories for changes
    * Uses efficient event polling mechanism (on Linux, Mac, Windows, BSD)
* Coalesces multiple filesystem events into one, for editors that use swap/backup files during saving
* By default, uses `.gitignore`, `.ignore`, and other such files to determine which files to ignore notifications for
* Support for watching files with a specific extension
* Support for filtering/ignoring events based on [glob patterns](https://docs.rs/globset/*/globset/#syntax)
* Launches the command in a new process group (can be disabled with `--no-process-group`)
* Optionally clears screen between executions
* Optionally restarts the command with every modification (good for servers)
* Optionally sends a desktop notification on command start and end
* Does not require a language runtime
* With `--emit-events-to=environment`, sets the following environment variables in the process:

    `$WATCHERDER_COMMON_PATH` is set to the longest common path of all of the below variables, and so should be prepended to each path to obtain the full/real path.

    | Variable name | Event kind |
    |---|---|
    | `$WATCHERDER_CREATED_PATH` | files/folders were created |
    | `$WATCHERDER_REMOVED_PATH` | files/folders were removed |
    | `$WATCHERDER_RENAMED_PATH` | files/folders were renamed |
    | `$WATCHERDER_WRITTEN_PATH` | files/folders were modified |
    | `$WATCHERDER_META_CHANGED_PATH` | files/folders' metadata were modified |
    | `$WATCHERDER_OTHERWISE_CHANGED_PATH` | every other kind of event |

    These variables may contain multiple paths: these are separated by the platform's path separator, as with the `PATH` system environment variable. On Unix that is `:`, and on Windows `;`. Within each variable, paths are deduplicated and sorted in binary order (i.e. neither Unicode nor locale aware).

    Event emission is disabled by default (`--emit-events-to=none`). Use `--emit-events-to=json-stdio` to send JSON events to the command's standard input instead.

## Anti-Features

* Not tied to any particular language or ecosystem
* Not tied to Git or the presence of a repository/project
* Does not require a cryptic command line involving `xargs`

## Usage Examples

Watch all JavaScript, CSS and HTML files in the current directory and all subdirectories for changes, running `make` when a change is detected:

    $ watcherder --exts js,css,html make

Call `make test` when any file changes in this directory/subdirectory, except for everything below `target`:

    $ watcherder -i "target/**" make test

Call `ls -la` when any file changes in this directory/subdirectory:

    $ watcherder -- ls -la

Call/restart `python server.py` when any Python file in the current directory (and all subdirectories) changes:

    $ watcherder -e py -r python server.py

Call/restart `my_server` when any file in the current directory (and all subdirectories) changes, sending `SIGKILL` to stop the command:

    $ watcherder -r --stop-signal SIGKILL my_server

Send a SIGHUP to the command upon changes (Note: using `-n` here we're executing `my_server` directly, instead of wrapping it in a shell:

    $ watcherder -n --signal SIGHUP my_server

Run `make` when any file changes, using the `.gitignore` file in the current directory to filter:

    $ watcherder make

Run `make` when any file in `lib` or `src` changes:

    $ watcherder -w lib -w src make

Run `bundle install` when the `Gemfile` changes:

    $ watcherder -w Gemfile bundle install

Run two commands:

    $ watcherder 'date; make'

Get desktop ("toast") notifications when the command starts and finishes:

    $ watcherder -N go build

Only run when files are created:

    $ watcherder --fs-events create -- s3 sync . s3://my-bucket

If you come from `entr`, note that the watcherder command is run in a shell by default. You can use `-n` or `--shell=none` to not do that:

    $ watcherder -n -- echo ';' lorem ipsum

On Windows, you may prefer to use Powershell:

    $ watcherder --shell=pwsh -- Test-Connection example.com

You can eschew running commands entirely and get a stream of events to process on your own:

```console
$ watcherder --emit-events-to=json-stdio --only-emit-events

{"tags":[{"kind":"source","source":"filesystem"},{"kind":"fs","simple":"modify","full":"Modify(Data(Any))"},{"kind":"path","absolute":"/home/code/rust/watcherder/crates/cli/README.md","filetype":"file"}]}
{"tags":[{"kind":"source","source":"filesystem"},{"kind":"fs","simple":"modify","full":"Modify(Data(Any))"},{"kind":"path","absolute":"/home/code/rust/watcherder/crates/lib/Cargo.toml","filetype":"file"}]}
{"tags":[{"kind":"source","source":"filesystem"},{"kind":"fs","simple":"modify","full":"Modify(Data(Any))"},{"kind":"path","absolute":"/home/code/rust/watcherder/crates/cli/src/args.rs","filetype":"file"}]}
```

Print the time commands take to run:

```console
$ watcherder --timings -- make
[Running: make]
...
[Command was successful, lasted 52.748081074s]
```

## Installation

### Pre-built binaries

See the [distribution options](../../doc/packages.md) for release archives and packages.

### Cargo (from source)

Only the latest Rust stable is supported, but older versions may work.

From the repository root:

    $ cargo install --locked --path crates/cli

## Migrating from Watchexec

Replace the `WATCHEXEC_` prefix with `WATCHERDER_` in your configuration and in
scripts that consume events. Watcherder does not read or emit the old variable names.
If you use a global ignore file, copy it from the `watchexec/ignore` configuration
path to `watcherder/ignore` (or from `.watchexec/ignore` to `.watcherder/ignore`
for the home-directory fallback).

| Use | Watcherder variables |
|---|---|
| Configure Watcherder | `WATCHERDER_FILTER_FILES`, `WATCHERDER_IGNORE_FILES`, `WATCHERDER_LOG`, `WATCHERDER_TMPDIR` |
| Read the event file in a child command | `WATCHERDER_EVENTS_FILE` |
| Read event paths in a child command | `WATCHERDER_COMMON_PATH`, `WATCHERDER_CREATED_PATH`, `WATCHERDER_META_CHANGED_PATH`, `WATCHERDER_OTHERWISE_CHANGED_PATH`, `WATCHERDER_REMOVED_PATH`, `WATCHERDER_RENAMED_PATH`, `WATCHERDER_WRITTEN_PATH` |

## Shell completions

Currently available shell completions:

- bash: `completions/watcherder.bash` should be installed to `/usr/share/bash-completion/completions/watcherder`
- elvish: `completions/watcherder.elv` should be installed to `$XDG_CONFIG_HOME/elvish/completions/`
- fish: `completions/watcherder.fish` should be installed to `/usr/share/fish/vendor_completions.d/watcherder.fish`
- nu: `completions/watcherder.nu` should be installed to `$XDG_CONFIG_HOME/nu/completions/`
- powershell: `completions/watcherder.ps1` should be installed to `$PROFILE/`
- zsh: `completions/_watcherder` should be installed to `/usr/share/zsh/site-functions/_watcherder`

If not bundled, you can generate completions for your shell with `watcherder --completions <shell>`.

## Manual

There's a manual page at `doc/watcherder.1`. Install it to `/usr/share/man/man1/`.
If not bundled, you can generate a manual page with `watcherder --manual > /path/to/watcherder.1`, or view it inline with `watcherder --manual` (requires `man`).

You can also [read a text version](../../doc/watcherder.1.md).

Note that it is automatically generated from the help text, so it is not as pretty as a carefully hand-written one.

## Advanced builds

These are additional options available with custom builds by setting features:

### PID1

If you're using Watcherder as PID1 (most frequently in containers or namespaces), and it's not doing what you expect, you can create a build with PID1 early logging: `--features pid1-withlog`.

If you don't need PID1 support, or if you're doing something that conflicts with this program's PID1 support, you can disable it with `--no-default-features`.

### Eyra

[Eyra](https://github.com/sunfishcode/eyra) is a system to build Linux programs with no dependency on C code (in the libc path). To build Watcherder like this, use `--features eyra` and a Nightly compiler.

This feature also lets you get early logging into program startup, with `RUST_LOG=trace`.
