# Parsing Library for AoE2 Data Files

This library is a Rust port of [genieutils-py](https://github.com/siegeEngineers/genieutils-py/).

This library can be used to read and write empires2_x2_p1.dat files for Age of Empires II Definitive Edition.

## Status

The library is fully functional, including both the Rust library and the Python bindings.
Unfortunately, the documentation is essentially non-existent and neither the Rust library nor the Python package have been published yet.

## Supported dat versions

The versions used by Age of Empires II Definitive Edition since its release in November 2019: 7.1 to 8.9.
The 6.6 of the only public pre-release build is supported too.
Unknown versions are rejected with an error.

No public build used 7.6, 7.9 to 8.3 or 8.5 to 8.7, so no real files of those versions have been tested. All others have been tested with every distinct dat file from Steam.

## Development

The Python bindings are managed with [uv](https://docs.astral.sh/uv/).

- `make build-dev` and `make build-release` build the Rust crates and the Python bindings, the latter as a wheel in `genieutils-python/dist/` for release builds.
- `make test` runs all tests. Put an `empires2_x2_p1.dat` in `genieutils/test/` and `genieutils-python/test/` first.
- `scripts/download_dats.py` downloads the dat files of all public builds to `dats/`, which `make test` then includes.
