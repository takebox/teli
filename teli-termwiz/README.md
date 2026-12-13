# Teli-termwiz

<!-- cargo-rdme start -->

This module provides the [`TermwizBackend`](https://docs.rs/teli-termwiz/latest/teli_termwiz/struct.TermwizBackend.html) implementation for the [`Backend`] trait. It uses
the [Termwiz] crate to interact with the terminal.

Most application authors should start with the main [`teli`] crate and only depend on
`teli-termwiz` directly when they specifically want the Termwiz backend or its advanced
terminal capabilities. This crate is the backend layer, not the primary docs.rs entry point for
building applications.

[`Backend`]: https://docs.rs/teli_core/latest/teli_core/backend/trait.Backend.html
[Termwiz]: https://crates.io/crates/termwiz

## Crate Organization

`teli-termwiz` is part of the Teli workspace that was modularized in version 0.30.0.
This crate provides the [Termwiz] backend implementation for Teli.

**When to use `teli-termwiz`:**

- You want to depend on the Termwiz backend crate directly
- You need Termwiz's advanced terminal capabilities

**When to use the main [`teli`] crate:**

- Building applications
- You want backend selection to stay behind Teli's re-exports

For detailed information about the workspace organization, see [ARCHITECTURE.md].

[`teli`]: https://crates.io/crates/teli
[ARCHITECTURE.md]: https://github.com/teli/teli/blob/main/ARCHITECTURE.md

<!-- cargo-rdme end -->
