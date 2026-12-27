"""Run a reference comparison with isolated KDV and KRR diagram caches."""
import hashlib
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile


ARM64_FONTS = {
    "opentype/noto/NotoSansCJK-Regular.ttc": "b76b0433203017ca80401b2ee0dd69350349871c4b19d504c34dbdd80541690a",
    "truetype/noto/NotoColorEmoji.ttf": "93cdc4ee9aa40e2afceecc63da0ca05ec7aab4bec991ece51a6b52389f48a477",
    "truetype/dejavu/DejaVuSans.ttf": "ae7b7855e115a5966d8b1b3f80f254ccc117ec86f9965e202ee2940453837280",
    "truetype/dejavu/DejaVuSansMono.ttf": "c805f9436dbc268644c1d9584f01a601a653e028e08fd74b9b949f6cf8304d88",
}


def check_arm64_fonts(root):
    differences = []
    for relative, expected in ARM64_FONTS.items():
        path = root / relative
        if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest() != expected:
            differences.append(str(path))
    for name in ("liberation", "liberation2"):
        path = root / "truetype" / name / "LiberationSans-Regular.ttf"
        if path.is_file():
            differences.append(str(path))
    if differences:
        raise SystemExit(
            "Linux ARM64 font mismatch with assets/reference/katana/preview_crops/linux-aarch64.md: "
            + ", ".join(differences)
        )


def run_score(command):
    # KRR の SVG キーにはフォントが入らないため、採点間で一時領域を共有しない。
    with tempfile.TemporaryDirectory(prefix="kdv-reference-") as temporary:
        base = Path(temporary).resolve()
        env = dict(os.environ, TMPDIR=str(base), KDV_DIAGRAM_CACHE_DIR=str(base / "diagrams"))
        if os.name == "nt":
            env.update(TMP=str(base), TEMP=str(base))
            if Path(command[0]).name == "cargo-guard":
                command = ["bash", *command]
        return subprocess.run(command, env=env, check=False).returncode


if __name__ == "__main__":
    if sys.platform == "linux" and platform.machine() in {"aarch64", "arm64"}:
        check_arm64_fonts(Path("/usr/share/fonts"))
    sys.exit(run_score(sys.argv[1:]))
