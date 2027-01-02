# PDF・Office文書のGPUIプレビュー

## Why

Zed v1.33.0の試作ではKDVの4形式を処理できた一方、文書処理をZedへ直接リンクするとWebRTCとV8のAbseilシンボルが重複した。GPUIホストから同じ文書処理を利用できる境界を設け、実際の入力、表示、タブの寿命を検証する。

## What Changes

- PDF、DOCX、PPTX、XLSXの読み取り専用フレームを表示し、ページ・シート移動とセル選択を扱うGPUIビューを追加する。
- GPUIホストがKDVの処理を別プロセスで呼べるようにする。既存の公開 `DocumentSession` と配布済み文書ワーカーを使う。
- 実ファイル、通常のGPUI入力、画素・テキスト・座標、取消と異常系を検証する。ホスト側の参照実装で直接リンク構成との比較を再現できるようにする。

## Capabilities

### New Capabilities

- `gpui-document-preview` は、ローカルPDF・Office文書の読み取り専用表示と、ホスト・文書処理間の入出力およびライフサイクルを扱う。

### Modified Capabilities

既存の仕様変更はない。

## Impact

KDV本体の公開 `DocumentSession`、配布済みOfficeワーカー、再現用のGPUIビューとホスト組み込み例が対象。Zed側は許可済みの一時検証環境で、通常のファイルを開く経路とタブを検査する。KRRのNode.jsによるMermaid実行はKRR #186および#192の範囲。
