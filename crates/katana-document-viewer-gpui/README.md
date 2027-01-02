# KDVのGPUI向け文書プレビュー

`DocumentPreview` はPDF、DOCX、PPTX、XLSXを読み取り専用で表示するGPUIビューです。ホストで文書を選び、アダプターにはローカルのパスとワーカー実行ファイルを渡します。

## ビルドと利用

ホストは既定の `gpui` 構成を使います。ワーカー実行ファイルは `worker` 構成でビルドし、既存の `kdv-office-worker` と `kdv-spreadsheet-worker` を同じディレクトリに置きます。

```sh
cargo build --locked --no-default-features --features worker --bin kdv-preview-worker
cargo run --locked --features standalone --example preview -- \
  /absolute/path/document.pdf target/debug/kdv-preview-worker /absolute/path/office-workers
```

サンプルは `standalone` 構成の `standalone_application()` でアプリケーションを生成し、新しいGPUIウィンドウを開きます。
既存ホストでは、自分のタブの文書エンティティとして `DocumentPreview::new` を呼びます。
同じタブで文書を変更する場合は `DocumentPreview::open` を呼びます。
Zedホストでは対象拡張子とローカルファイルの判定、ProjectItem登録、フォーカス、通常ファイルオープンへの処理委譲をホスト側で行います。

GPUIのエンティティ型を共有するため、ホストとアダプターは同じCargoソースのGPUIを使います。独立ホストには公開GPUI 0.3が選択されます。Zed v1.33.0では、[ホスト側サンプル](examples/zed/preview_item.rs)を使い、同版が固定するGPUIソースをホストの解決に適用します。

## ワーカーの検証

PDFは青・赤の2ページで、XLSXはAlpha・Betaの各シートに選択可能なセルがあります。Officeファイルを含む試料は、前回のZed試作の生成器を元に生成できます。このリポジトリのテストは利用側に配置した実ワーカーを起動します。

```sh
python3 -B tests/verify_worker.py target/debug/kdv-preview-worker /absolute/path/office-workers
python3 -B tests/generate_fixtures.py /absolute/path/generated-fixtures
cargo run --locked --features visual-tests --example verify_gpui -- \
  /absolute/path/generated-fixtures target/debug/kdv-preview-worker /absolute/path/office-workers
```

GPUIの画素・入力検査はmacOSで、表示とフォーカスを無効にしたウィンドウのMetalテクスチャから取得します。Zed実タブの検証は同じ試料をZedのファイルオープンから開く別の手順です。

## 直接リンクと別プロセスの比較

`verify_gpui` を `visual-tests` のみと `visual-tests,worker` で別々にビルドします。前者は表示側にKDVをリンクせず、後者は同じ文書セッションを同じプロセスで動かします。両方とも同じGPUIビューと入力を使います。

```sh
python3 -B tests/compare_backends.py \
  /absolute/path/process-host /absolute/path/direct-host \
  /absolute/path/kdv-preview-worker /absolute/path/office-workers \
  /absolute/path/generated-fixtures /absolute/path/comparison-results
```

`comparison.json` に初回表示、親子プロセスの観測RSS、実行ファイルのサイズ・リンク・SHA-256と入力の由来を保存します。別プロセス構成は、実ワーカーが異常終了した後、画面にエラーを出して再表示できることも検査します。
