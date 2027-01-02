#!/usr/bin/env bash
set -euo pipefail

: "${CARGO_TARGET_DIR:?set a disposable Cargo target directory}"
: "${KDV_PREVIEW_VERIFY_DIR:?set a disposable preview verification directory}"

preview_root=${KDV_PREVIEW_SOURCE:-crates/katana-document-viewer-gpui}
mkdir -p "$KDV_PREVIEW_VERIFY_DIR"
manifest="$preview_root/Cargo.toml"
native_target=$(rustc -vV | sed -n 's/^host: //p')

host_graph="$KDV_PREVIEW_VERIFY_DIR/host-graph.txt"
worker_graph="$KDV_PREVIEW_VERIFY_DIR/worker-graph.txt"
cargo tree --locked --manifest-path "$manifest" --target "$native_target" \
    --edges normal,build --prefix none > "$host_graph"
cargo tree --locked --manifest-path "$manifest" --target "$native_target" \
    --edges normal,build --prefix none --no-default-features --features worker > "$worker_graph"
python - "$host_graph" "$worker_graph" <<'PY'
from pathlib import Path
import sys

host, worker = (Path(path).read_text(encoding="utf-8") for path in sys.argv[1:])
host_names = {line.split()[0] for line in host.splitlines() if line.strip()}
worker_names = {line.split()[0] for line in worker.splitlines() if line.strip()}
if "gpui" not in host_names or {"katana-document-viewer", "katana-render-runtime", "katana-js-runtime", "v8"} & host_names:
    raise SystemExit("GPUI host must keep the document renderer in its worker")
if "katana-document-viewer" not in worker_names or any(name.startswith("gpui") for name in worker_names):
    raise SystemExit("document worker must keep GPUI outside its dependency graph")
PY

cargo fmt --manifest-path "$manifest" --check
cargo test --locked --manifest-path "$manifest" --no-default-features --lib
cargo clippy --locked --manifest-path "$manifest" -- -D warnings
cargo clippy --locked --manifest-path "$manifest" --no-default-features --features worker -- -D warnings

suffix=
case "$native_target" in
    *windows*) suffix=.exe ;;
esac

adapter_install=
if [[ -n "${KDV_PREVIEW_INSTALL_VERSION:-}" ]]; then
    adapter_install="$KDV_PREVIEW_VERIFY_DIR/adapter"
    cargo install --locked --debug --root "$adapter_install" --version "=$KDV_PREVIEW_INSTALL_VERSION" \
        --no-default-features --features worker --bin kdv-preview-worker katana-document-viewer-gpui
    worker="$adapter_install/bin/kdv-preview-worker$suffix"
else
    cargo build --locked --manifest-path "$manifest" --no-default-features --features worker --bin kdv-preview-worker
    worker="$CARGO_TARGET_DIR/debug/kdv-preview-worker$suffix"
fi

kdv_version=$(python - "$preview_root/Cargo.lock" <<'PY'
import sys
import tomllib

with open(sys.argv[1], "rb") as stream:
    packages = tomllib.load(stream)["package"]
package, = (package for package in packages if package["name"] == "katana-document-viewer")
if package["source"] != "registry+https://github.com/rust-lang/crates.io-index":
    raise SystemExit("Office workers must be installed from the published KDV package")
print(package["version"])
PY
)
install_root="$KDV_PREVIEW_VERIFY_DIR/kdv"
cargo install --locked --debug --root "$install_root" --version "=$kdv_version" \
    --bin kdv-office-worker --bin kdv-spreadsheet-worker katana-document-viewer

office_workers="$install_root/bin"
python -B "$preview_root/tests/verify_worker.py" "$worker" "$office_workers"
python - "$manifest" "$native_target" "$worker" "$install_root" "$suffix" "$adapter_install" "$kdv_version" \
    "$KDV_PREVIEW_VERIFY_DIR/worker-receipt.json" <<'PY'
import hashlib
import json
from pathlib import Path
import sys
import tomllib

manifest, target, worker, root, suffix, adapter_root, kdv_version, receipt = sys.argv[1:]
registry = "registry+https://github.com/rust-lang/crates.io-index"
with open(manifest, "rb") as stream:
    adapter = tomllib.load(stream)["package"]

def verify_install(path, package, version, executable_names):
    installs = json.loads((Path(path) / ".crates2.json").read_text(encoding="utf-8"))["installs"]
    entry = installs[f"{package} {version} ({registry})"]
    installed = {Path(name).stem for name in entry["bins"]}
    if entry["target"] != target or installed != set(executable_names):
        raise SystemExit(f"unexpected registry installation for {package} {version}")

def entry(path, package, version, source):
    binary = Path(path).resolve(strict=True)
    with binary.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    return {"package": package, "version": version, "source": source, "target": target, "binary": str(binary), "sha256": digest}

office_names = ("kdv-office-worker", "kdv-spreadsheet-worker")
verify_install(root, "katana-document-viewer", kdv_version, office_names)
if adapter_root:
    verify_install(adapter_root, adapter["name"], adapter["version"], ("kdv-preview-worker",))
workers = {"kdv-preview-worker": entry(worker, adapter["name"], adapter["version"], registry if adapter_root else "candidate")}
for name in office_names:
    workers[name] = entry(Path(root) / "bin" / (name + suffix), "katana-document-viewer", kdv_version, registry)
Path(receipt).write_text(json.dumps(workers, indent=2) + "\n", encoding="utf-8")
PY

if [[ "${KDV_RUN_GPUI_VISUAL_TEST:-0}" == 1 ]]; then
    fixtures="$KDV_PREVIEW_VERIFY_DIR/fixtures"
    python -B "$preview_root/tests/generate_fixtures.py" "$fixtures"
    visual_entry="$CARGO_TARGET_DIR/debug/examples/verify_gpui"
    process_host="$KDV_PREVIEW_VERIFY_DIR/verify-gpui-process"
    cargo build --locked --manifest-path "$manifest" --features visual-tests --example verify_gpui
    cp "$visual_entry" "$process_host"
    "$process_host" "$fixtures" "$worker" "$office_workers" process
    cargo build --locked --manifest-path "$manifest" --features visual-tests,worker --example verify_gpui
    python -B "$preview_root/tests/compare_backends.py" "$process_host" "$visual_entry" \
        "$worker" "$office_workers" "$fixtures" "$KDV_PREVIEW_VERIFY_DIR/comparison"
fi
