[![Crates.io page](https://badgen.net/crates/v/watcherder-filterer-ignore)](https://crates.io/crates/watcherder-filterer-ignore)
[![API Docs](https://docs.rs/watcherder-filterer-ignore/badge.svg)][docs]
[![Crate license: Apache 2.0](https://badgen.net/badge/license/Apache%202.0)][license]
[![CI status](https://github.com/oneschema/watcherder/actions/workflows/tests.yml/badge.svg)](https://github.com/oneschema/watcherder/actions/workflows/tests.yml)

# Watcherder filterer: ignore

_(Sub)filterer implementation for ignore files._

- **[API documentation][docs]**.
- Licensed under [Apache 2.0][license].
- Status: maintained.

This is mostly a thin layer above the [watcherder-ignore-files](../../ignore-files) crate, and is meant to be
used as part of another more general filterer. However, there's nothing wrong with using it
directly if all that's needed is to handle ignore files.

[docs]: https://docs.rs/watcherder-filterer-ignore
[license]: ../../../LICENSE
