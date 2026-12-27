#!/usr/bin/env bash
set -euo pipefail

stage=$1
recipe=$2
case "$OSTYPE" in
    msys*|cygwin*|win32*)
        # Windows では Python から bash を再探索すると別の実行環境を選び得る。
        # 一時出力を所有しないので、just が起動したシェルでそのまま実行する。
        export KDV_RUST_VERIFY_STAGE="$stage"
        path="$(cygpath -u "$recipe")"
        set --
        source "$path"
        ;;
    *)
        exec python3 scripts/maintenance/verification_recipes.py script "$stage" "$BASH" "$recipe"
        ;;
esac
