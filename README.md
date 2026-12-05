# Hynitron CST820 Touch Controller

[![Build Status](https://github.com/sunsided/cst820/workflows/Rust/badge.svg)](https://github.com/sunsided/cst820/actions)
[![codecov](https://codecov.io/gh/sunsided/cst820/graph/badge.svg)](https://codecov.io/gh/sunsided/cst820)

> Platform-agnostic Rust support for the Hynitron CST820 self-capacitive touch controller.

| Crate                                    | Description                                              |
|------------------------------------------|----------------------------------------------------------|
| [`cst820-registers`](https://github.com/sunsided/cst820/tree/main/cst820-registers)   | A typed map of the CST820's I²C registers.               |
| [`cst820`](https://github.com/sunsided/cst820/tree/main/cst820)                       | An `embedded-hal` 1.0 driver (blocking and async).       |
| [`cst820-sim`](https://github.com/sunsided/cst820/tree/main/cst820-sim)               | A behavioral model of the chip for tests and emulation.  |

The CST820 datasheet (V1.2) documents the I²C protocol and timing, but not the register map.
The register map used here follows the CST816 family, which the CST820 is compatible with.

## Emulation

The behavioral model in `cst820-sim` is used both as a fake I²C bus in host tests and as a
[Wokwi](https://wokwi.com) custom chip (`sim/wokwi-chip`). Example firmware in `examples/`
runs against the emulated chip using `wokwi-cli`.

**[Try it in the browser](https://wokwi.com/projects/480766558097043457)**: an ESP32-C3 talking to the emulated CST820 on
wokwi.com. Click the chip to drive touches and gestures.

### Use the chip in your own Wokwi project

Every [GitHub Release](https://github.com/sunsided/cst820/releases) carries the chip as
`chip.zip`. Add a `chip-cst820` part and this dependency to your `diagram.json`, with the
latest release version written without the tag's `v` (`@v0.2.2` fails to load):

```json
"dependencies": { "chip-cst820": "github:sunsided/cst820@0.2.2" }
```

This works on [wokwi.com](https://wokwi.com), in the Wokwi VS Code extension and with
`wokwi-cli`; nothing needs to be built.

### Run the example locally

Needs [`wokwi-cli`](https://docs.wokwi.com/wokwi-ci/cli-installation) and a
`WOKWI_CLI_TOKEN` from the [Wokwi CI dashboard](https://wokwi.com/dashboard/ci):

```sh
sim/wokwi-chip/build.sh
cd examples/esp32c3
cargo build --release
wokwi-cli . --scenario scenarios/touch.yaml --timeout 10000
```

[`sim/wokwi-chip`](https://github.com/sunsided/cst820/blob/main/sim/wokwi-chip/README.md) describes building the chip and its pins;
[`examples/esp32c3`](https://github.com/sunsided/cst820/blob/main/examples/esp32c3/README.md) the wiring and the scenario.

## Development

The [Taskfile](https://github.com/sunsided/cst820/blob/main/Taskfile.dist.yaml) wraps the common commands: `task ci` and
`task test` run what CI runs, `task sim` builds the Wokwi chip and the ESP32-C3 firmware
and runs the touch scenario. `task` lists everything.

## Releasing

[release-plz](https://release-plz.dev/) does the releases (see
[CONTRIBUTING.md](https://github.com/sunsided/cst820/blob/main/CONTRIBUTING.md)). Each merge to
`main` updates a release PR. Merging it tags the changed crates (`cst820-registers-vX.Y.Z`,
`vX.Y.Z` for `cst820`) and creates the GitHub Releases. Each tag runs the publish workflow, which
publishes the crate to crates.io via
[trusted publishing](https://crates.io/docs/trusted-publishing) (no API token in the
repository).

The GitHub Release of `cst820` also carries the Wokwi chip as `chip.zip`, with a
[build provenance attestation](https://docs.github.com/actions/security-for-github-actions/using-artifact-attestations):

```sh
gh attestation verify chip.zip -R sunsided/cst820
```

## Code of Conduct

We abide by the [Contributor Covenant][cc] and ask that you do as well.

## License

Copyright © 2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/cst820/blob/main/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/cst820/blob/main/LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/cst820/blob/main/LICENSE-MIT) or http://opensource.org/licenses/MIT)

[cc]: https://contributor-covenant.org
