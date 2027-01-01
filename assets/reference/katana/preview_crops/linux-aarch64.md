# Linux ARM64 の KatanA 参照画像

[KatanA 0.22.53](https://github.com/yukiyukiyukihiro/katana/tree/148c78d1d4b01ba3d5ebd0a90aaa919d2f782e2e) の独立した `katana-screenshot` で取得した。既存の画像を残し、Linux aarch64 のときだけこの組を使用する。KDV の描画結果を参照画像には使用していない。

全文書 PNG の現行の撮影記録は [Linux ARM64 の全文書 PNG 参照](../export_png/sample-linux-aarch64.md) にある。このページの書き出し寸法と SHA-256 は初回撮影の記録。

## 原本の確定

- Ubuntu 24.04.5、aarch64、Rust 1.100.0、Xvfb。KatanA のルートと `scripts/screenshot` の両方の Cargo.lock について crates.io の KRR 0.4.28 を確認した。KatanA 側の KUC は 0.9.0。独立した撮影バイナリの SHA-256 は `8b9d98ffbf0fe40342f267a799fc6da46c9060396a4e62b978971486ab5f81e5`。
- 本文 `sample.md` は `489360a81d60af20d67f8ea47e251732a194983431ea1ab261627490cc9009e1`、図 `sample_diagrams.md` は `88f5cfae620fa721cd0a53765402833dc6e705dfc27c6cd1808143530e043dd3`。両リポジトリのバイト列は一致した。
- Noto Sans CJK Regular の SHA-256 は `b76b0433203017ca80401b2ee0dd69350349871c4b19d504c34dbdd80541690a`、Noto Color Emoji は `93cdc4ee9aa40e2afceecc63da0ca05ec7aab4bec991ece51a6b52389f48a477`。
- 各入力は `scripts/screenshot/examples` の標準リクエストを使用した。プレビューでは外窓の幅と高さだけを 1286.5×2418.5、縦長では 1286.5×2873.5 に設定した。英語、14px、本文は明色、図は暗色、倍率2、スクロール0、操作表示なし。本文領域は1187×2225、縦長は1187×2680に一致した。
- 同じ入力を別の出力先に2回描画し、以下の各原本についてバイト単位の一致を確認した。書き出しは `sample-canonical-export-reference.json` が生成した1280×19348のPNGをそのまま使用した。

| 入力 | 原本PNGの SHA-256 |
| --- | --- |
| sample-typography-canonical-capture | `d077b7c07293f7c2a2e8e74e65f9478190afea335dbc1881008098cda97876b9` |
| sample-diagrams-canonical-capture | `fd3bf32f0dd9fa56e8c344a07dd5b86e82c18758bc5600162e4a8279e65f7cc6` |
| sample-diagrams-canonical-capture 縦長 | `a760a2146de85dd7ccfc6257e36173276a17529c51eb8704d13352544dcba721` |
| sample-canonical-export-reference | `f863e526e16b26b80bc465c64253cee6bc4cc1d72581caea5e56d7ca43015caa` |

## 比較位置と縮小

3つのプレビュー原本を撮影時の座標記録に基づき、左83・上328から2374×4450、縦長は2374×5360で切り抜いた。既存の `frame_score_preview_crop_resample.rs` の整数面積平均で1280×2400、縦長は1280×2890に変換した。比較対象4枚のダイジェストは `frame_score_reference_platform.rs` で検証する。

縦長の独立撮影でガントチャートの明るい行は2558〜2677にあり、従来の Linux 画像の2393〜2512から165画素下に移動していた。検査領域の高さ220行と末尾16行を維持して、この差だけ検査位置を移した。合否判定には候補画像に依存する座標補正を行わない。

本文の見出しでは KatanA の `source_anchors` の上端と `text_shapes` の文字の原点が異なる。本文領域先頭から見た H1 は18.03125と20.5、最初の水平線直後の H2 は193.5と195.5、続く H3 は243.359375と245.0。本文の描画行高は20.5。見出しの行高と文字原点の差を Linux 用の回帰テストに使用した。

## 再検証する環境

KatanA 撮影時の Ubuntu のフォントは `fonts-dejavu-core` と `fonts-dejavu-mono` が 2.37-8、`fonts-noto-cjk` が 1:20230817+repack1-3、`fonts-noto-color-emoji` が 2.047-0ubuntu0.24.04.1。Liberation Sans は入っていない。検査はデスクトップと分離した環境で実行する。

同じ実行ファイルに同じ `sample_diagrams.md` を渡し、KRR の生成した最初のフローチャートを比較した。撮影環境では360×512、`fonts-liberation` 1:2.1.5-3 を追加した環境では360×487だった。追加したフォントを外しても、KDV のキャッシュだけを変更すると以前の360×487の SVG が残り、後続の図が上にずれた。KRR 0.4.28 が使用する `katana-render-mermaid` 0.4.26 の一時 SVG のキーにはフォント構成が含まれない。

`just storybook-reference-score-artifact` は Linux ARM64 で主要4書体の SHA-256 と既知の競合を先に検査する。差がある場合は環境を変更せず該当パスを報告して停止する。採点ごとに `TMPDIR` と `KDV_DIAGRAM_CACHE_DIR` を分離し、子プロセスの終了後にその採点の一時領域だけを回収する。参照画像と採点出力は一時領域に含めない。個別に `cargo test` で同じ描画を検査する場合も、両変数には新しい一時領域を指定する。
