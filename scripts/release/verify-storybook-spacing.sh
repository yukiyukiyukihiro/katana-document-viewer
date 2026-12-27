#!/usr/bin/env bash
set -euo pipefail

# 採点用バイナリをビルドする前に、実窓の折り返しと表の余白を公開時と同じ条件で検査する。
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$script_dir/storybook-acceptance-setup.sh"
source "$script_dir/storybook-acceptance-spacing.sh"
test -s "$crop_dir/title-body.png"
test -s "$crop_dir/table-section.png"
python3 - "$MAGICK_BIN" "$crop_dir/table-section.png" <<'PY'
import sys
from pathlib import Path
from scripts.release.dod_table_section_metrics import acceptance_artifact_table_section_errors
from scripts.release.dod_text_band_metrics import acceptance_artifact_title_body_text_errors

magick, table = sys.argv[1:]
errors = acceptance_artifact_title_body_text_errors(magick)
errors.extend(acceptance_artifact_table_section_errors(magick, Path(table)))
if errors:
    raise SystemExit("\n".join(errors))
print("Storybook title, body and table spacing passed")
PY
