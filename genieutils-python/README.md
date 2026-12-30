# Genieutils-RS Python Bindings

See the [main README](../README.md) for installation and usage.

## Performance

Compared with genieutils-py 0.1.2, on Python 3.14 and an Intel Core Ultra 7 268V under WSL2, in December 2026.
Times are the median of three round trips in one process, and parsing includes decompression.

| Dat file | Library | Parsing | Serializing | Total | Peak memory |
|---|---|---|---|---|---|
| 8.9 (2026) | genieutils-rs | 0.81 s | 0.31 s | 1.13 s | 1.2 GB |
| | genieutils-py | 5.49 s | 2.01 s | 7.49 s | 2.2 GB |
| 7.8 (2024) | genieutils-rs | 0.53 s | 0.19 s | 0.74 s | 0.8 GB |
| | genieutils-py | 3.41 s | 1.25 s | 4.70 s | 1.5 GB |

To run it yourself, put an `empires2_x2_p1.dat` in `test/` and run:

```shell
uv sync --group compare
/usr/bin/time -v uv run --no-sync python test/test_basic.py
/usr/bin/time -v uv run --no-sync python test/test_compare.py
```
