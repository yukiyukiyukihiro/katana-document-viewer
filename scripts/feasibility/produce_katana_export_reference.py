"""Capture the independent KatanA PNG reference twice and record the exact inputs."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import tarfile
import tomllib

from verify_katana_reference_inputs import verify

ROOT = Path(__file__).resolve().parents[2]
SOURCE = "06350691b7188b0148e0d3a3399b205e28ac97a7"
REFERENCE_REQUEST = Path("scripts/screenshot/examples/sample-canonical-export-reference.json")
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
DEPENDENCIES = ("katana-markdown-model", "katana-render-runtime")
LOCKS = (Path("Cargo.lock"), Path("scripts/screenshot/Cargo.lock"))


def digest(path: Path) -> str:
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def planned_dependencies() -> dict:
    with (ROOT / "Cargo.lock").open("rb") as file:
        packages = tomllib.load(file)["package"]
    candidates = [row for row in packages if row["name"] in DEPENDENCIES]
    selected = {row["name"]: row for row in candidates}
    if len(candidates) != len(DEPENDENCIES) or selected.keys() != set(DEPENDENCIES) or any(
        row.get("source") != REGISTRY for row in selected.values()
    ):
        raise ValueError("the release lock must use the two published dependencies")
    return selected


def snapshot(checkout: Path, copy: Path) -> None:
    revision = subprocess.check_output(
        ["git", "-C", str(checkout), "rev-parse", f"{SOURCE}^{{commit}}"], text=True,
    ).strip()
    if revision != SOURCE:
        raise ValueError(f"unexpected KatanA revision {revision}")
    copy.mkdir()
    with subprocess.Popen(["git", "-C", str(checkout), "archive", SOURCE], stdout=subprocess.PIPE) as git:
        with tarfile.open(mode="r|", fileobj=git.stdout) as archive:
            archive.extractall(copy, filter="data")
        if git.wait() != 0:
            raise ValueError("failed to archive the independent source")


def hashes(source: Path) -> dict[str, str]:
    return {path.relative_to(source).as_posix(): digest(path)
            for path in sorted(source.rglob("*")) if path.is_file()}


def prepare(checkout: Path, copy: Path, selections: dict) -> dict:
    snapshot(checkout, copy)
    originals = hashes(copy)
    manifest = copy / "Cargo.toml"
    content = manifest.read_text(encoding="utf-8")
    for name, row in selections.items():
        content, count = re.subn(
            rf'^({re.escape(name)} = )"[^"]+"$', rf'\g<1>"{row["version"]}"', content, flags=re.M,
        )
        if count != 1:
            raise ValueError(f"must locate one dependency declaration for {name}")
    manifest.write_text(content, encoding="utf-8")
    for lock in LOCKS:
        toml = lock.with_suffix(".toml")
        command = ["cargo", "update", "--manifest-path", str(toml)]
        for name, row in selections.items():
            subprocess.run(command + ["--package", name, "--precise", row["version"]], cwd=copy, check=True)
        with (copy / lock).open("rb") as file:
            rows = tomllib.load(file)["package"]
        for name, expected in selections.items():
            row, = [item for item in rows if item["name"] == name]
            if any(row[field] != expected[field] for field in ("version", "source", "checksum")):
                raise ValueError(f"{lock} has a different release for {name}")
    after = hashes(copy)
    changed = {name: value for name, value in after.items() if value != originals.get(name)}
    if originals.keys() != after.keys() or changed.keys() != {
        "Cargo.toml", *(lock.as_posix() for lock in LOCKS)
    }:
        raise ValueError("only the producer manifest and its two locks may change")
    fixture = digest(ROOT / "assets/fixtures/katana/sample.md")
    verify(copy, selections["katana-render-runtime"]["version"], fixture)
    return {"fixture_sha256": fixture, "producer_changed_files": changed,
            "producer_sha256": after, "producer_files": len(after)}


def capture(copy: Path, scratch: Path, output: Path) -> dict:
    runner = []
    if platform.system() == "Linux":
        runner = ["xvfb-run", "-a"]
    target = scratch / "target"
    binary = target / "screenshot-harness" / "release" / "katana-screenshot"
    worker = target / "release" / "kdv-office-worker"
    proofs = []
    for attempt in ("first", "second"):
        cache = scratch / attempt
        cache.mkdir()
        env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_BUILD_JOBS="2",
                   CARGO_INCREMENTAL="0", CARGO_PROFILE_RELEASE_DEBUG="0", TMPDIR=str(cache), KDV_DIAGRAM_CACHE_DIR=str(cache / "diagrams"))
        if runner:
            env.update(WGPU_BACKEND="vulkan", LIBGL_ALWAYS_SOFTWARE="1")
        with (output / (attempt + ".log")).open("w", encoding="utf-8") as log:
            subprocess.run(
                runner + ["bash", "scripts/screenshot/generate-sample-export-reference.sh", str(output / attempt)],
                env=env, cwd=copy, stdout=log, stderr=subprocess.STDOUT, check=True,
            )
        image = output / attempt / "sample.png"
        with image.open("rb") as file:
            header = file.read(24)
        if header[:16] != b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR":
            raise ValueError("capture did not emit a PNG")
        dimensions = [int.from_bytes(header[i:i+4], "big") for i in (16, 20)]
        if dimensions[0] != 1280 or dimensions[1] < 1000:
            raise ValueError(f"unexpected export dimensions: {dimensions}")
        proofs.append({"dimensions": dimensions, "png_sha256": digest(image),
                       "runner_sha256": digest(binary), "worker_sha256": digest(worker)})
    if proofs[0] != proofs[1]:
        raise ValueError("independent export did not produce repeatable PNGs and binaries")
    return proofs[0]


def linux_fonts() -> dict[str, dict[str, str]]:
    if platform.system() != "Linux":
        return {}
    fonts = {}
    for family in ("Trebuchet MS", "Verdana", "Arial", "sans-serif", "Noto Sans CJK JP"):
        value = subprocess.check_output(["fc-match", "-f", "%{file}", family], text=True)
        file = Path(value)
        fonts[family] = {"path": str(file), "sha256": digest(file)}
    return fonts


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--katana", type=Path, required=True)
    parser.add_argument("--scratch", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    scratch, output = args.scratch.resolve(), args.output.resolve()
    scratch.mkdir()
    output.mkdir()
    copy = scratch / "katana-producer"
    dependencies = planned_dependencies()
    evidence = prepare(args.katana.resolve(), copy, dependencies)
    result = capture(copy, scratch, output)
    if hashes(copy) != evidence.pop("producer_sha256"):
        raise ValueError("producer source changed during capture")
    data = {
        "producer_commit": SOURCE, **evidence, **result, "runs": 2,
        "platform": platform.platform(), "machine": platform.machine(),
        "request_sha256": digest(copy / REFERENCE_REQUEST),
        "dependencies": {name: {k: row[k] for k in ("version", "source", "checksum")}
                         for name, row in dependencies.items()},
        "release_lock_sha256": digest(ROOT / "Cargo.lock"),
        "rustc": subprocess.check_output(["rustc", "-Vv"], text=True).strip(),
        "fonts": linux_fonts(),
    }
    for source, name in (
        ("Cargo.toml", "producer-Cargo.toml"),
        ("Cargo.lock", "producer-Cargo.lock"),
        ("scripts/screenshot/Cargo.lock", "producer-screenshot-Cargo.lock"),
    ):
        shutil.copyfile(copy / source, output / name)
    (output / "receipt.json").write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(data, indent=2))


if __name__ == "__main__":
    main()
