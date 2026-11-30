# Changelog

Notable changes to the Tetra toolchain (`tetractl` and `hedron-ncl`).

## [0.1.1] - 2026-11-30

`hedron-ncl` stays 0.8.1 and is not republished.

### Fixed

- `pack` prints a `tetractl` import hint, `tetractl check|eval <world.ncl> --import-path <dir>`, instead of the `facet ncl` one, because Facet 0.10.0 removes `facet ncl`.

### Docs

- README and AGENTS no longer point at `facet ncl`; parity is described against Facet `0d66def5`, the last release with the in-process VM that CI pins as the oracle.
- The root `LICENSE` now carries the full Apache-2.0 text. The license is unchanged.

## [0.1.0] - 2026-11-28

First real `tetractl` release on crates.io (0.0.1 was a placeholder).

### Added

- `tetractl` hosts the Nickel VM in `hedron-ncl`: `check`, `eval`, `pack`, `gen`, `apply`, and `doctor`.
- `apply` evaluates once, freezes a bundle, and hands off to `FACET_BIN apply --frozen -` (requires Facet **0.9.0** or newer).

