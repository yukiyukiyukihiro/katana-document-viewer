# Linux x86_64 の全文書 PNG 参照

[KatanA v0.22.56](https://github.com/yukiyukiyukihiro/katana/tree/06350691b7188b0148e0d3a3399b205e28ac97a7) の標準の `scripts/screenshot/generate-sample-export-reference.sh` で書き出した。撮影元の公開 KDV は 0.5.23。本体と撮影ランナーの両 lockfile で crates.io の KMM 0.2.8 と KRR 0.4.32 を確認した。

- Ubuntu 24.04 x86_64、Rust 1.101.0、Xvfb。入力 SHA-256 は `489360a81d60af20d67f8ea47e251732a194983431ea1ab261627490cc9009e1`。撮影環境のフォントとランナーのハッシュ、両 lockfile、出力は [独立撮影の記録](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/53106178624/artifacts/18389194276) に保存した。
- 一時キャッシュと出力先を分けて実行した。2回とも 1280×19145 px、SHA-256 は `f2282792d75fa3a97c0097d52ea8a2f8fde86e0e2d72a1c7c0ef8376632f6ad6` で、バイト単位で一致した。
- 同じ参照を使う [KDV の単独比較](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/53106178624/job/164449764257) は既存基準95点に対して100点。本文と図のプレビュー画像は引き続き既存の画像で比較する。

旧参照は KatanA v0.22.50、コミット `3fe40f42956e18f6458d787671f4d05a6c09de24` から [独立生成した結果](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/50396140774)。1280×19191 px、SHA-256 は `4c214167792e1dcb5d36a737d74c37d6fc2d5918c38b1e06125275d113424bd9`。
