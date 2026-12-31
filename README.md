# Parsing Library for AoE2 Data Files

[![CI](https://github.com/ZetaTwo/genieutils-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/ZetaTwo/genieutils-rs/actions/workflows/ci.yml)

A Rust library, with Python bindings, for reading and writing the `empires2_x2_p1.dat` files of Age of Empires II Definitive Edition.
It is a port of [genieutils-py](https://github.com/SiegeEngineers/genieutils-py/).

## Status

Reading and writing work in both Rust and Python, for all [versions below](#supported-dat-versions).
There is little documentation so far, and neither the Rust crate nor the Python package has been published, so install them from Git.

## Usage

Both examples change the cost of Loom to 69 gold.

### Rust

```shell
cargo add --git https://github.com/ZetaTwo/genieutils-rs genieutils
```

```rust
use std::fs::File;

use genieutils::DatFile;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut datfile = DatFile::from_reader(File::open("empires2_x2_p1.dat")?)?;
    datfile.tech_tree[22].attribute_cost.0.amount = 69;
    datfile.to_writer(File::create("modded.dat")?)?;
    Ok(())
}
```

Use `parse_compressed` and `pack` for files that are already in memory. The `serde` feature makes all types serializable, for example to JSON.

### Python

Building the package requires a Rust toolchain.

```shell
uv add "genieutils-rs @ git+https://github.com/ZetaTwo/genieutils-rs#subdirectory=genieutils-python"
```

```python
from pathlib import Path

from genieutils_rs import DatFile

datfile = DatFile.parse_compressed(Path("empires2_x2_p1.dat").read_bytes())
datfile.tech_tree[22].attribute_cost[0].amount = 69
Path("modded.dat").write_bytes(datfile.pack())
```

All types can be created by passing their fields, for example `RgeEffect(name="Example", effect_list=[])`.

## Names

Types and fields have their original names from the game, which most other tools don't use. See [NAMES.md](NAMES.md) for a list of both.

## Supported dat versions

The version is read from the file, and a file is saved in the version it was read from. Unknown versions are rejected with an error.

| Version | First public build | Files tested | Changes from the previous supported version |
|---|---|---|---|
| 6.6 | 2019-10-18 (pre-release) | 1 | |
| 7.1 | 2019-11-08 | 7 | Spawning, upgrade, destruction and research graphics, minimum collision size, Wwise terrain sounds, total sound probability |
| 7.2 | 2020-04-30 | 7 | Tasks stored per unit, third drop site, repeatable techs, 32-bit unit string IDs |
| 7.3 | 2021-01-28 | 3 | Charge attacks, bonus damage resistance |
| 7.4 | 2021-07-12 | 5 | Hero glow graphic |
| 7.5 | 2022-07-05 | 6 | 32-bit tech string IDs |
| 7.6 | – | – | Conversion time and chance modifiers |
| 7.7 | 2023-05-16 | 7 | Blast damage |
| 7.8 | 2024-07-18 | 4 | Any number of drop sites |
| 7.9 | – | – | Damage reflection, friendly fire damage |
| 8.0 | – | – | Charge target |
| 8.1 | – | – | Button icon, tooltips and hotkey action |
| 8.2 | – | – | Charge projectile, attack priority, invulnerability level |
| 8.3 | – | – | Idle attack graphic |
| 8.4 | 2025-05-06 | 3 | Interrupt frame, garrison firepower, second attack graphic |
| 8.5 | – | – | Tasks can be disabled |
| 8.6 | – | – | Multiple train locations per unit |
| 8.7 | – | – | Hotkey stored per train location instead of per unit |
| 8.8 | 2025-08-20 | 7 | Multiple research locations per tech |
| 8.9 | 2026-07-07 | 3 | 16-bit unit count in the tech tree |

"Files tested" counts the distinct dat files from the public Steam builds up to October 2026. All of them have identical contents after being read and saved.
Versions marked "–" were never in a public build. They follow the layouts of [Tapsa's genieutils](https://github.com/Tapsa/genieutils) and have only been tested with converted files.

The types are the same for all versions. Fields that a version doesn't have get a default value, and changing one of them makes saving fail instead of losing the change.
The exception is `RgeMasterStaticObject.hotkey_id`, which is `None` from 8.7 on.

## Development

The Python bindings are managed with [uv](https://docs.astral.sh/uv/).

- `make build-dev` and `make build-release` build the Rust crates and the Python bindings, the latter as a wheel in `genieutils-python/dist/` for release builds.
- `make test` runs all tests. Put an `empires2_x2_p1.dat` in `genieutils/test/` and `genieutils-python/test/` first.
- `scripts/download_dats.py` downloads the dat files of all public builds to `dats/`, which `make test` then includes.
