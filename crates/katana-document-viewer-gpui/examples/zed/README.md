# Zed v1.33.0での組み込み検証

Zedの検証用コピーの起動クレートに `preview_item.rs` を組み込み、`mod preview_item;` で読み込みます。`preview_item::PreviewConfiguration::register` にプレビューワーカーの実行ファイルと、公開KDVのOffice・Spreadsheetワーカーを置いたディレクトリを渡します。

`workspace::init` とZed組み込みのオープナーの登録後に呼びます。Zedは最後に登録したオープナーから調べます。対象形式以外は登録済みのオープナーへ処理を委ねます。 [Zed v1.33.0の登録順](https://github.com/zed-industries/zed/blob/v1.33.0/crates/workspace/src/workspace.rs#L1232-L1237)

ZedのロックにあるGPUIは `zed-industries/gpui` の `72729192efec27c9f1072f5fba3c272dc38ee2fa` です。検証用ホストの `Cargo.toml` で、アダプターが使うGPUIにも同じGitソースを適用します。

```toml
[patch.crates-io]
gpui = { git = "https://github.com/zed-industries/gpui", rev = "72729192efec27c9f1072f5fba3c272dc38ee2fa" }
```

検証用ホストが使う `gpui` の依存指定と上の `rev` を揃え、ロックを解決した後で `cargo metadata --locked` を実行します。ホストとアダプターの `gpui` 依存が同じpackage IDを指すことを確認します。

## 受け入れ手順

`tests/generate_fixtures.py` から生成した4形式を、Zedのファイルオープンかプロジェクトツリーから開きます。

| 入力 | 確認する動作 |
| --- | --- |
| `kdv-zed-two-page.pdf` | 読み取り専用タブで青い1ページ目を表示し、Nextで赤い2ページ目、Previousで青に戻る。ページ番号と画素を照合する。 |
| `kdv-zed-document.docx` と `kdv-zed-slide.pptx` | タブに試料の本文・スライドを描画する。空白を除く画素と表示範囲を照合する。 |
| `kdv-zed-two-sheet.xlsx` | AlphaからBetaへ移動し、B2を選択して `KDV-ZED-BETA-B2` と選択位置を照合する。Alphaに戻る。 |
| 通常のテキストファイル | 既存の編集タブを使い、入力・保存・タブ切り替えを確認する。 |

読み込み中のタブ破棄、同じ文書の再オープン、破損ファイル、ワーカー不在・終了も別に検査します。プレビューで扱わない拡張子とリモートのプロジェクトはZedの通常のファイル処理を利用します。

文書Aの読み込み中に別のタブへ切り替え、ペイン間で移動してからAへ戻ります。Aの読み込み結果と選択が同じ項目に反映されることを検査します。次にAの最後のタブを実際に閉じてワーカーのPIDが回収されたことを確認し、同じパスを再オープンする場合と文書Bを開く場合の両方で古い応答が表示されないことを検査します。

## 記録する証跡

Zedとアダプターのソース、両方のCargo.lock、ワーカー、使用した試料、バイナリのハッシュを記録します。Zedビルド時のリンクログとタブ実行時の画像・操作ログは別々に保存します。直接リンク構成と別プロセス構成の測定には、同じ試料と同じGPUI版を使います。別プロセス構成はZedと子プロセスの両方を計測します。
