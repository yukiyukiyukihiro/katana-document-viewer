## Why

[#73](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/73) の大型サイドバー初回失敗には再試行の記録しか残っていない。古い実装のエラーがどの操作を識別できるか検証する。Linux ARM64 の3種類の画像比較と、KAL 0.7.0 が検出した1,595件も今回の対象とする。

## What Changes

- 失敗時と同じソースを使い、操作順による影響、入力欠落、書き出し先欠落を分けて確認する。
- 画像の生成環境と参照の選択方法を検証し、既存の独立した参照画像と95点の基準を維持する。
- ライブラリ、サンプル、Storybook で変換、描画、操作、テストの責務を整理し、KAL 全規則を通常の検査に含める。

## Capabilities

### New Capabilities

- `verification-reproducibility` で、実行条件をそろえた回帰検査と、失敗の判別に必要な記録を定める。

### Modified Capabilities

KDV 利用側の公開 API の変更はない。

## Impact

対象は KDV の Rust ワークスペース、例、画像評価、検査手順と公開依存。既存の検査対象と証跡は維持し、利用中の出力先や共有キャッシュを削除しない。
