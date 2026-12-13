# Teli-termion

<!-- cargo-rdme start -->

This module provides the [`TermionBackend`](https://docs.rs/teli-termion/latest/teli_termion/struct.TermionBackend.html) implementation for the [`Backend`] trait. It uses
the [Termion] crate to interact with the terminal.

Most application authors should start with the main [`teli`] crate and only depend on
`teli-termion` directly when they specifically want the Termion backend. This crate is the
backend layer, not the primary docs.rs entry point for building applications.

[`Backend`]: https://docs.rs/teli_core/latest/teli_core/backend/trait.Backend.html
[Termion]: https://docs.rs/termion

## Crate Organization

`teli-termion` is part of the Teli workspace that was modularized in version 0.30.0.
This crate provides the [Termion] backend implementation for Teli.

**When to use `teli-termion`:**

- You want to depend on the Termion backend crate directly
- You prefer Termion's Unix-focused approach

**When to use the main [`teli`] crate:**

- Building applications
- You want backend selection to stay behind Teli's re-exports

For detailed information about the workspace organization, see [ARCHITECTURE.md].

[`teli`]: https://crates.io/crates/teli
[ARCHITECTURE.md]: https://github.com/teli/teli/blob/main/ARCHITECTURE.md

<!-- cargo-rdme end -->
