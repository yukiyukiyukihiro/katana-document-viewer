"""Publish a sidebar capture only after all five frames came from this invocation."""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


STAGES = ("-file-hover", "-file-click", "-settings-hover", "-settings-click", "")


def frames(output: Path) -> list[Path]:
    return [output.with_stem(output.stem + suffix) for suffix in STAGES]


def validate(candidate: Path, destination: Path) -> None:
    if destination.is_symlink() or destination.exists() and not destination.is_file():
        raise ValueError(f"invalid sidebar destination: {destination}")
    if candidate.is_symlink() or not candidate.is_file():
        raise ValueError(f"missing new sidebar image: {candidate}")
    with candidate.open("rb") as stream:
        if stream.read(8) != b"\x89PNG\r\n\x1a\n":
            raise ValueError(f"invalid sidebar PNG: {candidate}")
        stream.seek(-12, os.SEEK_END)
        if stream.read() != bytes.fromhex("0000000049454e44ae426082"):
            raise ValueError(f"incomplete sidebar PNG: {candidate}")


def publish(attempt: Path, output: Path) -> None:
    # 古い5枚が揃っていても、今回の途中出力だけで合格させない。
    pairs = list(zip(frames(attempt), frames(output), strict=True))
    for source, destination in pairs:
        validate(source, destination)
    for source, destination in pairs:
        source.replace(destination)


def record_partial(attempt: Path) -> None:
    evidence = {}
    for path in frames(attempt):
        if path.is_file() and not path.is_symlink():
            evidence[path.name] = hashlib.sha256(path.read_bytes()).hexdigest()
    print("sidebar attempt:", attempt.parent, json.dumps(evidence, sort_keys=True), file=sys.stderr)


def capture(output: Path, command: list[str]) -> int:
    output.parent.mkdir(parents=True, exist_ok=True)
    if os.name == "nt" and Path(command[0]).name == "cargo-guard":
        command = ["bash", *command]
    # 同じファイルシステム上で画像ごとに置換できるよう、出力の親を使用する。
    directory = Path(tempfile.mkdtemp(dir=output.parent, prefix="sidebar-"))
    attempt = directory / output.name
    try:
        result = subprocess.run([*command, "--screenshot-output", str(attempt)], check=False)
        if result.returncode:
            return result.returncode
        publish(attempt, output)
    finally:
        if any(directory.iterdir()):
            record_partial(attempt)
        else:
            directory.rmdir()
    return 0


if __name__ == "__main__":
    if len(sys.argv) < 4 or sys.argv[-2] != "--screenshot-output":
        sys.exit("expected capture command ending in --screenshot-output PATH")
    sys.exit(capture(Path(sys.argv[-1]), sys.argv[1:-2]))
