# KDV #133の分担と引継ぎ

| 担当 | 担当内容 |
| --- | --- |
| `zed_acceptance_inventory` | Zed v1.33.0の公式ソースからWorkspace・Editor・ネイティブ画素検査の入口を確認。隔離領域に必要なCMakeを用意し、公式チェックサムを照合 |
| `gpui_publish_contract` | source SHA、crateの由来、3ワーカーの版とハッシュ、独立利用側の公開手順を読み取りで確認 |
| 主担当 | GPUIとワーカーの境界、実データの受入、ロックとリンクの比較、コミット・必須検査・保護マージ・公開の実行と統合判断 |

分離した調査と準備は `collaboration.spawn_agent` で `gpt-5.6-luna`、reasoning `medium` を指定した。主担当はZedの公式ソース、Cargoの依存グラフ、公開ワークフローの検証条件を照合した。

- delegation-exception: `直列のクリティカルパス` / file: `crates/katana-document-viewer-gpui/src/protocol.rs` / file: `.github/workflows/gpui-adapter.yml`

着手条件と公開KDVのロックを固定した後、主担当がワーカーのプロトコルとビューを同一候補に統合した。画素、入力、取消、ワーカーの回収を確認してから同じ試料で構成を比較する。Zedの実タブ検証では隔離したソースと一件のビルド出力を使い、最小PDFからOffice・シート・編集回帰へ順に進む。保護マージと初回公開はレビューと同じコミットの必須検査が揃ってから行う。

着手条件と依存の証拠は [KDV #133](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/133#issuecomment-8301091154) に記録した。
