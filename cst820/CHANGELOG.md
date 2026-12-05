# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0](https://github.com/sunsided/cst820/compare/v0.2.3...v0.3.0) - 2026-12-05

### Changed

- [**breaking**] The re-exported `registers` module follows `cst820-registers`, which now
  builds on `hardware-registers` 0.5 (see its changelog).
- `Cst820::new`, `with_address`, `release`, `Touch::from_bytes` and `Touch::pressed` are
  `#[must_use]`. The fallible methods document their errors.

## [0.2.3] - 2026-11-15

[0.2.3]: https://github.com/sunsided/cst820/releases/tag/v0.2.3

### Changed

- Dropped `#![deny(warnings)]`, so a warning added by a newer compiler can no longer
  fail the docs.rs build.

## [0.2.2] - 2026-11-15

[0.2.2]: https://github.com/sunsided/cst820/releases/tag/v0.2.2

No changes; released alongside `cst820-registers` 0.2.2, which shares the version.

## [0.2.1] - 2026-11-15

[0.2.1]: https://github.com/sunsided/cst820/releases/tag/v0.2.1

### Fixed

- `Touch::pressed` no longer reports a touch for invalid data (e.g. every register
  reading `0xFF`) or for lift events; it requires one or two fingers and a down or
  contact event.

### Changed

- The blocking and async drivers are generated from one definition. The public API is
  unchanged.

## [0.2.0] - 2026-11-15

[0.2.0]: https://github.com/sunsided/cst820/releases/tag/v0.2.0

### Changed

- [**breaking**] `read_register` requires `ReadableRegister`, and `modify_register`
  requires a register that is both readable and writable (`cst820-registers` 0.2,
  `hardware-registers` 0.4).

## [0.1.0] - 2026-11-15

[0.1.0]: https://github.com/sunsided/cst820/releases/tag/v0.1.0

### Added

- Blocking driver on `embedded-hal` 1.0 and async driver on `embedded-hal-async` 1.0
  (`async` feature): touch readout, chip identification, project and firmware
  version, gesture, interrupt and auto-sleep
  configuration, deep sleep, and hardware reset.
