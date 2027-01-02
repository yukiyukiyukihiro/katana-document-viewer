# GPUI文書プレビューの実装と検査

<!-- subagent-spark-harness-strict-start -->

## 1. 基準と依存の確認

- [x] 1.1 公開KDV・KRR、ロック、既存Zed試作を照合し、着手・公開の前提を [#133](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/133#issuecomment-8301091154) に記録する。 delegation-exception: `直列のクリティカルパス`
- [x] 1.2 KDV通常構成、GPUIホスト、文書処理プロセスのCargo依存を照合する。ホストの実際のリンクも検査する。 delegation-exception: `直列のクリティカルパス`

## 2. 実装と回帰検査

- [x] 2.1 KDV公開 `DocumentSession` を別プロセスで呼ぶフレーム・入力境界を実装し、通常のPDF・Officeワーカーを使う。 delegation-exception: `直列のクリティカルパス`
- [x] 2.2 GPUIビューでページ描画、セル表示、ページ・シート移動、セル選択を扱う。UIスレッドとワーカーの寿命を分ける。 delegation-exception: `直列のクリティカルパス`
- [x] 2.3 実入力による描画・GPUI操作と、破損入力、ワーカーの欠落・異常終了、再オープン、GPUIウィンドウを閉じた後の回収を検査する。 delegation-exception: `直列のクリティカルパス`
- [x] 2.4 ホストサンプルを用意し、直接リンクと別プロセスの依存・リンク・配布サイズ・初回表示・メモリ・障害時挙動を照合する。 delegation-exception: `直列のクリティカルパス`
- [ ] 2.5 許可済みの独立環境でZedの通常オープン、実タブ表示・操作、タブ切替・再オープンと通常編集の回帰を検証する。 delegation-exception: `直列のクリティカルパス`

## 3. 正式検査と配布

- [ ] 3.1 通常構成とGPUI構成のビルド・既存API回帰、行数・AST・既定品質・カバレッジを通過する。通常のDraftレビューと3 OS必須CIを回収する。 delegation-exception: `直列のクリティカルパス`
- [ ] 3.2 保護マージ・正式公開・公開版の新規取得と実利用を検証し、#133に結果を記録する。統合済みローカルブランチと不要な検証出力を整理する。 delegation-exception: `直列のクリティカルパス`
