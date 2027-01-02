#!/usr/bin/env python3
"""Measure identically rendered previews with separate and direct document processing."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import signal
import statistics
import subprocess
import sys
import time


def identify(path: Path):
    with path.open("rb") as stream:
        return {"path": str(path), "bytes": path.stat().st_size, "sha256": hashlib.file_digest(stream, "sha256").hexdigest()}


def memory(root: int):
    rows = subprocess.check_output(["ps", "-axo", "pid=,ppid=,rss="], text=True)
    processes = {pid: (parent, rss) for pid, parent, rss in (map(int, line.split()) for line in rows.splitlines())}
    parents = {root}
    while True:
        children = {pid for pid, (parent, _) in processes.items() if parent in parents}
        if children <= parents:
            break
        parents.update(children)
    return sum(processes[pid][1] for pid in parents if pid in processes) * 1024


def run(command, prefix: Path):
    with prefix.with_suffix(".log").open("w", encoding="utf-8") as log:
        environment = os.environ | {"KDV_PREVIEW_MEASURE_ONLY": "1"}
        process = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT, start_new_session=True, env=environment)
        peak = 0
        deadline = time.monotonic() + 120
        try:
            while process.poll() is None:
                if time.monotonic() > deadline:
                    raise TimeoutError(f"Preview did not complete. See {log.name}")
                peak = max(peak, memory(process.pid))
                time.sleep(0.025)
        finally:
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
    if process.returncode != 0:
        raise RuntimeError(f"Preview verification failed ({process.returncode}). See {log.name}")
    times = {}
    for line in prefix.with_suffix(".log").read_text().splitlines():
        if line.startswith("first-frame-ms"):
            tag, value = line.split("=", 1)
            kind = tag.partition(".")[2] or "pdf"
            if kind in times:
                raise RuntimeError(f"Repeated first frame for {kind}. See {prefix}")
            times[kind] = float(value)
    if set(times) != {"pdf", "docx", "pptx", "xlsx"} or not peak:
        raise RuntimeError(f"Missing first frame or RSS measurement. See {prefix}")
    return {"first_frame_ms": times, "peak_process_tree_rss_bytes": peak, "log": str(prefix.with_suffix(".log"))}


def inspect_links(binary: Path):
    symbols = subprocess.check_output(["nm", "-gU", str(binary)], text=True)
    return {
        "v8_symbols": sum("_ZN2v8" in line or "katana_js_runtime" in line for line in symbols.splitlines()),
        "abseil_symbols": sum("_ZN4absl" in line for line in symbols.splitlines()),
        "dynamic_libraries": subprocess.check_output(["otool", "-L", str(binary)], text=True).splitlines()[1:],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("process_host", type=Path)
    parser.add_argument("direct_host", type=Path)
    parser.add_argument("preview_worker", type=Path)
    parser.add_argument("office_workers", type=Path)
    parser.add_argument("fixtures", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--runs", type=int, default=3)
    args = parser.parse_args()
    if sys.platform != "darwin" or args.runs < 1:
        parser.error("the hidden Metal test requires macOS and at least one run")
    args.output.mkdir(parents=True, exist_ok=False)
    package = Path(__file__).resolve().parents[1]
    results = {"platform": platform.platform(), "sample_interval_ms": 25, "binaries": {}, "inputs": [], "runs": {}}
    results["source"] = [identify(package / "Cargo.toml"), identify(package / "Cargo.lock")]
    for directory in (package / "src", package / "examples"):
        results["source"].extend(identify(file) for file in sorted(directory.rglob("*.rs")))
    for file in sorted(args.fixtures.iterdir()):
        if file.is_file():
            results["inputs"].append(identify(file))
    paths = {"process": args.process_host, "direct": args.direct_host, "broker": args.preview_worker}
    paths.update({name: args.office_workers / name for name in ("kdv-office-worker", "kdv-spreadsheet-worker")})
    results["binaries"] = {name: identify(path) for name, path in paths.items()}
    results["links"] = {name: inspect_links(paths[name]) for name in ("process", "direct", "broker")}
    if results["links"]["process"]["v8_symbols"] != 0:
        raise RuntimeError("the separate-process host contains V8 symbols")
    for iteration in range(args.runs):
        order = ("process", "direct") if iteration % 2 == 0 else ("direct", "process")
        for mode in order:
            command = [str(paths[mode].resolve()), str(args.fixtures), str(args.preview_worker), str(args.office_workers), mode]
            results["runs"].setdefault(mode, []).append(run(command, args.output / f"{mode}-{iteration + 1}"))
    results["medians"] = {
        mode: {
            "first_frame_ms": {kind: statistics.median(attempt["first_frame_ms"][kind] for attempt in attempts)
                               for kind in ("pdf", "docx", "pptx", "xlsx")},
            "peak_process_tree_rss_bytes": statistics.median(attempt["peak_process_tree_rss_bytes"] for attempt in attempts),
        }
        for mode, attempts in results["runs"].items()
    }
    (args.output / "comparison.json").write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(results["medians"]))


if __name__ == "__main__":
    main()
