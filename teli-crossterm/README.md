# Teli-crossterm

<!-- cargo-rdme start -->

This crate provides [`CrosstermBackend`](https://docs.rs/teli-crossterm/latest/teli_crossterm/struct.CrosstermBackend.html), an implementation of the [`Backend`] trait for the
[Teli] library. It uses the [Crossterm] library for all terminal manipulation.

Most application authors should start with the main [`teli`] crate, which re-exports this
backend and provides higher-level setup helpers. Reach for `teli-crossterm` directly when
you need to depend on the backend crate itself, choose the Crossterm version explicitly, or
integrate with Crossterm APIs beyond Teli's higher-level surface.

## Crossterm Version and Re-export

`teli-crossterm` requires you to specify a version of the [Crossterm] library to be used.
This is managed via feature flags. The highest enabled feature flag of the available
`crossterm_0_xx` features (e.g., `crossterm_0_28`, `crossterm_0_29`) takes precedence. These
features determine which version of Crossterm is compiled and used by the backend. Feature
unification may mean that any crate in your dependency graph that chooses to depend on a
specific version of Crossterm may be affected by the feature flags you enable.

Teli will support at least the two most recent versions of Crossterm (though we may increase
this if crossterm release cadence increases). We will remove support for older versions in major
(0.x) releases of `teli-crossterm`, and we may add support for newer versions in minor
(0.x.y) releases.

To promote interoperability within the [Teli] ecosystem, the selected Crossterm crate is
re-exported as `teli_crossterm::crossterm`. This re-export is essential for authors of widget
libraries or any applications that need to perform direct Crossterm operations while ensuring
compatibility with the version used by `teli-crossterm`. By using
`teli_crossterm::crossterm` for such operations, developers can avoid version conflicts and
ensure that all parts of their application use a consistent set of Crossterm types and
functions.

For example, if your application's `Cargo.toml` enables the `crossterm_0_29` feature for
`teli-crossterm`, then any code using `teli_crossterm::crossterm` will refer to the 0.29
version of Crossterm.

For more information on how to use the backend, see the documentation for the
[`CrosstermBackend`](https://docs.rs/teli-crossterm/latest/teli_crossterm/struct.CrosstermBackend.html) struct.

[Teli]: https://teli.rs
[Crossterm]: https://crates.io/crates/crossterm
[`Backend`]: https://docs.rs/teli_core/latest/teli_core/backend/trait.Backend.html

## Crate Organization

`teli-crossterm` is part of the Teli workspace that was modularized in version 0.30.0.
This crate provides the [Crossterm] backend implementation for Teli.

**When to use `teli-crossterm`:**

- You want to depend on the Crossterm backend crate directly
- You need fine-grained control over the selected Crossterm version
- You integrate with Crossterm APIs alongside Teli and want the re-exported
  `teli_crossterm::crossterm` path

**When to use the main [`teli`] crate:**

- Building applications
- You want the common Teli path that already includes the Crossterm backend by default
- You want the backend and higher-level terminal setup in one crate

For detailed information about the workspace organization, see [ARCHITECTURE.md].

[`teli`]: https://crates.io/crates/teli
[ARCHITECTURE.md]: https://github.com/teli/teli/blob/main/ARCHITECTURE.md

<!-- cargo-rdme end -->
