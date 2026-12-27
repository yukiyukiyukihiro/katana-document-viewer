<!-- subagent-spark-harness-strict-start -->

## 1. 初回の入出力と復旧

- [x] 1.1 初回の出力状態と再試行の記録を照合する。 証跡: https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/73#issuecomment-8112761483 delegation-exception: `直列のクリティカルパス`
- [x] 1.2 当時のソースで共有画面と単独起動、2種類の欠落と復旧を検査する。 証跡: `rtk proxy just storybook-window-sidebar-large-screenshot-smoke` と `sidebar-reproduction.md` delegation-exception: `直列のクリティカルパス`
- [x] 1.3 現行版でエラーの識別、再試行後の画像の鮮度を検証する。 証跡: `rtk proxy just storybook-window-sidebar-large-screenshot-smoke` delegation-exception: `直列のクリティカルパス`

## 2. リリースの品質

- [x] 2.1 Linux ARM64 で独立した3画像の差を分解し、95点以上を確認する。 証跡: `rtk proxy just storybook-reference-score-artifact` delegation-exception: `直列のクリティカルパス`
- [x] 2.2 責務別に解消した KAL の全件を統合し、通常の CI と負例で検査する。 証跡: `rtk proxy just ast-lint` delegation-exception: `直列のクリティカルパス`
- [x] 2.3 依存、Actions、200行上限、ワークスペースの検査とカバレッジを確認する。 証跡: `rtk proxy just coverage` delegation-exception: `直列のクリティカルパス`
- [x] 2.4 公開候補の検証根拠を記録する。 証跡: `rtk proxy just storybook-reference-score-artifact` と `verification.md` delegation-exception: `直列のクリティカルパス`

[分担した実装・調査](handoff.md)を一つの候補に統合し、上の各項目は主担当が順に判定する。[公開候補の検証記録](verification.md)と[初回失敗の記録](sidebar-reproduction.md)を参照。
