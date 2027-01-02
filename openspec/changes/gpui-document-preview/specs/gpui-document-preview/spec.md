# GPUI文書プレビュー

## Purpose

ローカルのPDF・DOCX・PPTX・XLSXをGPUIホストの読み取り専用表示で扱い、文書処理・描画・操作の結果を入力ごとに検証できるようにする。

## ADDED Requirements

### Requirement: Read-only paged and spreadsheet content

GPUIアダプターはKDVの公開文書セッションからページと表を受け取り、読み取り専用の画面に表示しなければならない（MUST）。

#### Scenario: Render and navigate paged documents

- **WHEN** PDF、DOCXまたはPPTXを開き、画面上の操作で次または前のページへ移動する
- **THEN** KDVが返すページ、位置、フレームを表示し、PDFの移動と復帰およびDOCX・PPTXの表示内容が実ファイルに対する期待値と一致する

#### Scenario: Select a cell after changing sheets

- **WHEN** XLSXのシートを切り替えてセルをクリックする
- **THEN** 対応するシート名、セル文字列、選択座標がKDVの結果と一致する

### Requirement: Backend ownership and lifetime

ホストに依存したファイル判定とタブ管理はホストに置き、文書の取得と再描画はUIスレッドの外で行わなければならない（MUST）。

#### Scenario: Replace or close a busy preview

- **WHEN** 読み込み中のプレビューを閉じるか別の文書を開く
- **THEN** 古い処理結果が新しい文書に反映されず、不要になったワーカーが終了する

#### Scenario: Report invalid input or worker failure

- **WHEN** 破損ファイルを開くか、必要なワーカーが見つからないか異常終了する
- **THEN** 失敗理由をビューから取得でき、ホストの通常操作を続けられる

### Requirement: Published integration and reproducible verification

GPUI利用構成と通常構成を独立して検証しなければならない（MUST）。

#### Scenario: Retrieve and execute the released adapter

- **WHEN** 空の利用側環境がレジストリから正式版を取得する
- **THEN** アダプター、処理用プロセス、Office・Spreadsheetワーカーを用いた実ファイルの表示と操作が成功し、取得版と根拠が対応する

#### Scenario: Compare direct and isolated host integration

- **WHEN** 同じホスト・文書入力で直接リンクと別プロセスを検査する
- **THEN** 依存とリンク、配布サイズ、初回表示、親子プロセスのメモリと障害時の挙動がソース、lock、バイナリ、入力に紐付けて記録される
