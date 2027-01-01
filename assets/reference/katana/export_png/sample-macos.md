# macOS の全文書 PNG 参照

[KatanA v0.22.56](https://github.com/yukiyukiyukihiro/katana/tree/06350691b7188b0148e0d3a3399b205e28ac97a7) の通常の書き出しを、標準の `scripts/screenshot/generate-sample-export-reference.sh` で独立実行した。撮影元の公開 KDV は 0.5.23。本体と撮影ランナーの両 lockfile で crates.io の KMM 0.2.8 と KRR 0.4.32 を確認した。

- macOS 27.2.1 arm64、Rust 1.101.0。撮影ランナーの SHA-256 は `053b6ce8215742473c3d710214a6cfcee4a301450b6efd57b478f0c5c03e549e`。
- 同一の `sample.md` の SHA-256 は `489360a81d60af20d67f8ea47e251732a194983431ea1ab261627490cc9009e1`。生成元の変更は依存マニフェストと2つの lockfile のみ。取得時と生成完了時で残りのファイルが一致した。
- 別の一時キャッシュと出力先で2回書き出した。PNG はともに 1280×19200 px、SHA-256 `1247941c95ed01975115c19bdcd2b3cf293dec6daef8503c0b2ea3c6c3e24a96`、バイト単位で一致。

KMM が縦棒を含む文を段落と判断するため、旧参照より高さが46 px短い。全文書の既存スコアは95点を合格とし、プレビューの切り出しには従来の画像を使用する。
