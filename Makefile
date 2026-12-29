default: build-release

build-release:
	cargo build --release
	cd genieutils-python && uv build --wheel

build-dev:
	cargo build
	cd genieutils-python && uv sync

build-docs:
	cargo doc --no-deps

# Requires empires2_x2_p1.dat in genieutils/test and genieutils-python/test
test:
	cargo test
	cd genieutils-python && uv run pytest

.PHONY: default build-release build-dev build-docs test
