# Linux ARM64 の全文書 PNG 参照

[KatanA v0.22.56](https://github.com/yukiyukiyukihiro/katana/tree/06350691b7188b0148e0d3a3399b205e28ac97a7) の標準の `scripts/screenshot/generate-sample-export-reference.sh` で書き出した。撮影元の公開 KDV は 0.5.23。本体と撮影ランナーの両 lockfile で crates.io の KMM 0.2.8 と KRR 0.4.32 を確認した。

- Ubuntu 24.04 aarch64、Rust 1.101.0、Xvfb。主要4書体のハッシュと Liberation Sans がないことを既存の検査で確認した。入力 SHA-256 は `489360a81d60af20d67f8ea47e251732a194983431ea1ab261627490cc9009e1`。[独立撮影の記録](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/53106178624/artifacts/18390223050) にランナー、両 lockfile、入力、画像の情報を保存した。
- 一時キャッシュと出力先を分けて実行した。2回とも 1280×19302 px、SHA-256 は `04a2e9e7aecdda196b0ecc2256bc3a9f80eca62c73d4b741dda3065182f5bf7b` で、バイト単位で一致した。
- 同じ参照を使う [KDV の単独比較](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/53106178624/job/164449764497) は既存基準95点に対して100点。以前の撮影記録と、現在も使うプレビュー画像の出典は [ARM64 プレビューの記録](../preview_crops/linux-aarch64.md) にある。
