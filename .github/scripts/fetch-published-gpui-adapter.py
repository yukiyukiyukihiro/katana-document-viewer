#!/usr/bin/env python3
"""Fetch and verify the exact adapter package produced by the protected merge."""

import hashlib
import json
from pathlib import Path
import re
import sys
import tarfile
import time
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen


NAME = "katana-document-viewer-gpui"
INDEX = f"https://index.crates.io/ka/ta/{NAME}"
RETRY_LIMIT = 20
RETRY_INTERVAL = 5


def retrieve(url: str) -> bytes:
    request = Request(url, headers={"User-Agent": "KDV GitHub release verification"})
    with urlopen(request, timeout=20) as response:
        return response.read()


def wait_for_index(version: str) -> str:
    for attempt in range(RETRY_LIMIT):
        try:
            entries = [json.loads(line) for line in retrieve(INDEX).splitlines()]
            matches = [entry for entry in entries if entry["name"] == NAME and entry["vers"] == version]
            if matches:
                entry, = matches
                if entry["yanked"]:
                    raise RuntimeError(f"{NAME} {version} was yanked")
                return entry["cksum"]
        except HTTPError as error:
            if error.code != 404 and error.code < 500:
                raise
        except URLError as error:
            print(f"Registry lookup failed: {error}", file=sys.stderr)
        if attempt + 1 < RETRY_LIMIT:
            time.sleep(RETRY_INTERVAL)
    raise RuntimeError(f"{NAME} {version} did not reach the public index")


def fetch_verified(version: str, expected_sha: str, output: Path) -> None:
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version) or not re.fullmatch(r"[0-9a-f]{40}", expected_sha):
        raise ValueError("expected a release version and a full Git commit SHA")
    output.mkdir(parents=True, exist_ok=False)
    archive = output / f"{NAME}-{version}.crate"
    expected_checksum = wait_for_index(version)
    url = f"https://static.crates.io/crates/{NAME}/{archive.name}"
    archive.write_bytes(retrieve(url))
    with archive.open("rb") as stream:
        actual = hashlib.file_digest(stream, "sha256").hexdigest()
    if actual != expected_checksum:
        raise RuntimeError("the adapter archive does not match the public index checksum")
    with tarfile.open(archive, "r:gz") as files:
        files.extractall(output, filter="data")
    package = output / f"{NAME}-{version}"
    source = json.loads((package / ".cargo_vcs_info.json").read_text(encoding="utf-8"))
    if source["git"]["sha1"] != expected_sha or source["git"].get("dirty"):
        raise RuntimeError("the adapter archive does not come from the requested clean Git commit")
    evidence = {"version": version, "source_sha": expected_sha, "archive_sha256": actual, "archive": url}
    (output / "public-provenance.json").write_text(json.dumps(evidence, indent=2) + "\n", encoding="utf-8")
    print(package.resolve())


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("expected a version, source SHA, and output directory")
    fetch_verified(sys.argv[1], sys.argv[2], Path(sys.argv[3]))
