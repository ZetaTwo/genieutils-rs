#!/usr/bin/env python3
"""Download empires2_x2_p1.dat from every public build of AoE2 DE.

Requires DepotDownloader (https://github.com/SteamRE/DepotDownloader) and a Steam account
that owns the game. Log in once, interactively, to save the login:

    DepotDownloader -app 813780 -username NAME -remember-password

The manifest list contains rows copied from https://steamdb.info/depot/813781/manifests/.
Rows with a branch tag are skipped, since those builds can't be downloaded without access
to the branch.

Files are saved as <date>_<file version>_<manifest>.dat. Builds sharing the same dat file
are downloaded but stored once. index.tsv in the output directory lists every processed
build, and those are skipped when the script is run again. Remove a line to retry it.
"""

import argparse
import datetime
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile
import time
import zlib
from pathlib import Path
from typing import NamedTuple

APP_ID = 813780
DEPOT_ID = 813781
DAT_PATH = "resources/_common/dat/empires2_x2_p1.dat"
DATE_FORMAT = "%d %B %Y – %H:%M:%S UTC"
DEFAULT_OUTPUT_DIR = Path(__file__).resolve().parent.parent / "dats"
NO_DAT = "-"

LOGIN_FAILURES = (
    "Access token was rejected",
    "Unable to get steam3 credentials",
    "InitializeSteam failed",
    "Enter account password",
)


class Build(NamedTuple):
    manifest_id: str
    date: str


class DownloadError(Exception):
    """This build could not be downloaded"""


class SteamError(Exception):
    """No build can be downloaded until this is resolved"""


def parse_manifest_list(path: Path) -> list[Build]:
    builds = []
    for line_no, line in enumerate(path.read_text("utf-8").splitlines(), start=1):
        if not line.strip() or line.startswith("#"):
            continue
        try:
            date, _age, manifest = [f.strip() for f in line.split("\t") if f.strip()]
            manifest_id, *tag = manifest.split()
            day = datetime.datetime.strptime(date, DATE_FORMAT).date().isoformat()
            if not manifest_id.isdigit():
                raise ValueError(f"invalid manifest id {manifest_id!r}")
        except ValueError as e:
            sys.exit(f"{path}:{line_no}: {e}")
        if not tag:
            builds.append(Build(manifest_id, day))
    return builds


def download_dat(executable: str, username: str, build: Build, workdir: Path) -> Path | None:
    """Return the path of the downloaded file, or None if the build has no dat file."""
    filelist = workdir / "filelist.txt"
    filelist.write_text(f"{DAT_PATH}\n")
    target = workdir / "depot"
    cmd = [
        executable,
        *("-app", str(APP_ID)),
        *("-depot", str(DEPOT_ID)),
        *("-manifest", build.manifest_id),
        *("-os", "windows"),
        *("-username", username),
        "-remember-password",
        *("-filelist", str(filelist)),
        *("-dir", str(target)),
    ]
    try:
        result = subprocess.run(
            cmd,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            timeout=600,
        )
        output, returncode = result.stdout, result.returncode
    except subprocess.TimeoutExpired as e:
        output, returncode = e.output or b"", None

    text = output.decode(errors="replace")
    if "RateLimitExceeded" in text:
        raise SteamError("Steam rate limit hit, wait a while and run this again")
    if any(marker in text for marker in LOGIN_FAILURES):
        raise SteamError(
            "Steam login missing or expired, log in with:\n"
            f"  {executable} -app {APP_ID} -username {username} -remember-password"
        )
    if returncode != 0:
        reason = "timed out" if returncode is None else f"exit code {returncode}"
        raise DownloadError(f"{reason}: {' | '.join(text.splitlines()[-3:])}")
    return next((p for p in target.rglob("*.dat") if p.is_file()), None)


def file_version(data: bytes) -> str:
    try:
        header = zlib.decompressobj(wbits=-15).decompress(data, 8)
    except zlib.error as e:
        raise DownloadError(f"not a dat file: {e}") from e
    if not header.startswith(b"VER "):
        raise DownloadError(f"not a dat file, starts with {header!r}")
    return header[4:].rstrip(b"\0").decode("ascii", errors="replace")


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("manifest_list", type=Path)
    parser.add_argument(
        "--username",
        default=os.environ.get("STEAM_USERNAME"),
        help="Steam account name (default: $STEAM_USERNAME)",
    )
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT_DIR)
    parser.add_argument("--limit", type=int, help="process at most this many builds")
    parser.add_argument(
        "--delay",
        type=float,
        default=10,
        help="seconds between builds, Steam rate limits logins (default: 10)",
    )
    args = parser.parse_args()
    if not args.username:
        parser.error("--username or $STEAM_USERNAME is required")
    executable = shutil.which("DepotDownloader")
    if executable is None:
        parser.error("DepotDownloader not found on PATH")

    builds = parse_manifest_list(args.manifest_list)
    args.output_dir.mkdir(parents=True, exist_ok=True)
    index_path = args.output_dir / "index.tsv"
    done: set[str] = set()
    files_by_hash: dict[str, str] = {}
    if index_path.exists():
        for line in index_path.read_text().splitlines():
            _date, manifest_id, _version, sha1, name = line.split("\t")
            done.add(manifest_id)
            files_by_hash[sha1] = name

    todo = [build for build in builds if build.manifest_id not in done][: args.limit]
    print(f"{len(builds)} public builds, {len(done)} already processed, {len(todo)} to do")

    failures = 0
    for i, build in enumerate(todo):
        if i:
            time.sleep(args.delay)
        print(f"[{i + 1}/{len(todo)}] {build.date} {build.manifest_id}: ", end="", flush=True)
        # Inside the output directory, so that the final rename is atomic
        with tempfile.TemporaryDirectory(dir=args.output_dir, prefix=".tmp-") as tmp:
            try:
                path = download_dat(executable, args.username, build, Path(tmp))
                if path is None:
                    version = sha1 = name = NO_DAT
                    print("has no dat file")
                else:
                    data = path.read_bytes()
                    version, sha1 = file_version(data), hashlib.sha1(data).hexdigest()
                    if sha1 in files_by_hash:
                        name = files_by_hash[sha1]
                        print(f"{version}, same as {name}")
                    else:
                        name = f"{build.date}_{version}_{build.manifest_id}.dat"
                        path.rename(args.output_dir / name)
                        files_by_hash[sha1] = name
                        print(version)
            except DownloadError as e:
                print(f"FAILED, {e}")
                failures += 1
                continue
            except SteamError as e:
                print("ABORTED")
                print(e, file=sys.stderr)
                return 2
        with index_path.open("a") as index:
            print(build.date, build.manifest_id, version, sha1, name, sep="\t", file=index)

    versions: dict[str, set[str]] = {}
    if index_path.exists():
        for line in index_path.read_text().splitlines():
            _date, _manifest_id, version, sha1, _name = line.split("\t")
            if version != NO_DAT:
                versions.setdefault(version, set()).add(sha1)
    print("\nDistinct dat files per version:")
    for version in sorted(versions):
        print(f"  {version}: {len(versions[version])}")
    if failures:
        print(f"{failures} builds failed, run again to retry them")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
