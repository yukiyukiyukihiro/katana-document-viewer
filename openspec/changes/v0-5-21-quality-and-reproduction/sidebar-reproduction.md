# #73 大型サイドバーの初回失敗をどこまで特定できるか

11月29日の版を変更せずに同じ順序で20回、大型だけで20回実行した。全40回で5枚の画像が揃った。入力を失う場合と出力先を失う場合は、別々の操作で当時と同じエラーと途中までの画像を再現できた。初回にどちらが起きたか、別のパスが失われたかを判定できる記録は残っていない。

## 初回と再試行の境界

- [初回のジョブ](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/46257009862) は 2026-11-29 11:34:26 UTC に Linux x86_64 で `ENOENT` を返した。当時は再試行だけがシステムコールを記録した。[保存されたトレース](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/46257009862/artifacts/15308632473) の 1372–1373 行で PID 16520 は hover 画像 449,497 バイトを確認したが、click 画像は存在しなかった。
- [当時の処理順](https://github.com/yukiyukiyukihiro/katana-document-viewer/blob/c4d561ba04d7fec4d621ff72ff295d7e22561511/tools/kdv-storybook/src/window_loop.rs#L545-L598) では、ウィンドウの作成、最初の描画、ファイルへのホバーと保存の後にクリックを処理し、選択文書を開いて再描画し、次の画像を保存する。残った画像からは、最初のファイル作成後からクリック画像の作成までに調査範囲を絞れる。画像の存在だけで書き込み完了までは保証できない。
- 再試行の PID 16523 が hover を作り直したのは 87780 行。88369・88399・102215 行で `sample_basic.md` の属性を取得し、88418 行で読み取りに成功、103611 行で click 画像の作成に成功した。通常のディレクトリに対する `readlink` の `EINVAL` はこの成功試行にも含まれる。初回の失敗箇所の証拠には使えない。
- [後続9件の調査](../v0-5-20-workspace-quality/sidebar-investigation.md) でも大型の撮影は全件成功している。

## 再現条件と判定

元のコミット `c4d561ba04d7fec4d621ff72ff295d7e22561511` を独立した Ubuntu 24.04 aarch64 上で Rust 1.100.0 と当時のロックファイルでビルドした。CPUとフォント環境に差があるため、当時の x86_64 ランナーでの発生率は推定しない。

| 試行 | 試行ごとの Xvfb | 結果 |
| --- | --- | --- |
| 当時の順序 | 同一画面で標準、狭幅、大型の順に当時の just レシピを実行 | 大型20/20成功 |
| 単独 | 新しい画面で大型だけを起動 | 大型20/20成功 |
| 入力を欠落 | 別コピーで hover 書き込み開始後に選択文書を除去 | `statx(sample_basic.md) = -1 ENOENT` |
| 出力を欠落 | click の保存先だけを存在しない親ディレクトリ配下へ向ける | `openat(file-click.png, O_WRONLY\|O_CREAT\|O_TRUNC\|O_CLOEXEC) = -1 ENOENT` |

通常の40回は計64.61秒。各回で開始後に更新された2048×1496のPNGが5枚あることをヘッダー・更新時刻で確認し、各段階の画像のSHA-256も全40回で一致した。hover は448,924バイト。共有画面で先行2回を実行するだけでは発生しなかった。両方の欠落試験で終了値は1、エラーは次の表示で一致し、生成されたのは hover だけだった。各条件を復旧すると同じ出力パスに5枚が再生成された。2組の失敗と復旧は計5.74秒。

```text
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

| 試験前後の確認対象 | SHA-256 |
| --- | --- |
| kdv-storybook release | `853c477ecf79da6a01f16657ebe6a051e56368a56862f6c87ca74306e0f99db9` |
| Cargo.lock | `b49b903c327fd3dca239091710be3f9c3f3c0084d59018fb17e66834ee2a12e0` |
| Justfile | `93669a5387eda54bfcdece77a2158c560e802d96baa3f5e66c0a68fd9288f459` |
| 大型 hover | `4a76eee4f58f3bac1d38c642a46cf0f71592358b0fd2f378d364737e0bcfb853` |
| 大型 click | `d1a9bf0fa477072f474aaace303550194d4fadf7dbe008126b4aa004b05927d2` |

初回の同じ観測結果を二つの異なる失敗操作で説明できる。初回原因の断定や待機時間の追加には根拠がない。以後は初回から操作種別・パス・OSエラーを記録し、復旧時に古い画像を成功と誤認しないことを、入力と保存先の両方について検査する。

## v0.5.21 での照合

同じ Ubuntu 24.04 aarch64 で、同じ2種類の通常試験をそれぞれ20回繰り返した。共有画面での先行2回を含む20組と大型単独20回のすべてで、開始後に更新された2048×1496のPNGが5枚揃った。各段階の画像は同一版の40回でバイト単位で一致した。旧版と今回で同時実行していたビルドが異なるので、実行時間の差を性能の比較には用いない。

| 操作 | 欠落時の記録 | 同じ出力先で復旧後 |
| --- | --- | --- |
| 選択文書の参照 | `refresh-scene`、`metadata`、`sample_basic.md`、OS エラー2 | 5枚すべて通常時と一致 |
| クリック画像の保存 | `canvas-png`、`create-png`、`file-click.png`、OS エラー2 | 5枚すべて通常時と一致 |

ホバーとクリックで選択対象を共有し、クリック後の選択文書のラベルを照合してから再描画する。別の文書が選択された場合は、画像が変化していても失敗とする。設定変更のクリックも、操作の不成立と値の未変更を区別する。リリース検査では初回に記録した失敗証跡を残して、同じ出力先を再利用したときに新しい画像かどうかを確認する。

### 過去の出力を含む再実行

12月27日の候補で、11月29日の `ENOENT` とは症状の異なる失敗も1回発生した。前回の5枚を残し、標準・狭幅・大型の順に撮影したところ、アプリの終了値は0だったが、検査が大型のホバー画像だけを未更新として拒否した。前後とも inode 3430494、mtime と ctime はともに 1798354723999604022 ns、サイズ426815バイトで、SHA-256 も同じだった。残る4枚は更新された。11月の初回はホバー画像だけが残り、後続の4枚がなかった。

同じ実行ファイルと操作順でホバー画像への書き込みを記録すると、PNG の先頭8バイトの `write` が成功し、同じ inode の更新時刻が進んだ。システムコール追跡を外し、ファイルの変更通知で観測した40回でも、5枚それぞれで書き込み完了が40回あった。失敗時に実際にどんな書き込みが行われたかは断定できない。

前回の画像が混入する余地をなくすため、標準・狭幅・大型とも毎回空のディレクトリに撮影する。全5枚の存在、先頭と終端を確認してから、同じファイルシステムで1枚ずつ所定のパスへ移す。欠落・途中終了の場合は前回の組を置き換えず、今回の部分出力とハッシュを調査用に残す。公開先での更新判定と、元のアプリが失敗したときの終了値は維持した。

変更後に3種類を1回ずつ実行すると、15枚すべてでファイルが入れ替わった。さらに同じ2種類の通常試験で、大型の各保存先に40回ずつ移動完了の通知があり、全200枚について寸法、更新時刻と SHA-256 を照合した。本文と表の配置を調整した後にも改めて40回実行し、全200枚の寸法、更新時刻と SHA-256 を照合した。下記のハッシュはこの最後の試行のもの。途中の失敗を含めて無失敗という意味ではない。

### 繰り返しの条件

`Cargo.lock` を固定して `cargo build --release --locked -p kdv-storybook` を実行する。GNOME等の作業中のデスクトップを使用せず、Linux の Xvfb に限定する。標準・狭幅・大型は一つの画面、次の大型は新しい画面になる。各実行の直前の時刻を保存し、5つの出力について更新時刻、PNGシグネチャ、幅と高さ、SHA-256を確認した。

```bash
xvfb-run -a bash -euc 'just storybook-window-sidebar-screenshot-smoke && just storybook-window-sidebar-narrow-screenshot-smoke && just storybook-window-sidebar-large-screenshot-smoke'
xvfb-run -a just storybook-window-sidebar-large-screenshot-smoke
```

### 公開候補の識別

- Cargo.lock の SHA-256 は `adb6c095fd5b0d8ba11058a4418f3d67920a276add490be080c9a5635e7fe4be`。
- 実行ファイルの SHA-256 は `3e9f4aa8fa4e5ca402bfc3405c1ceea6951a6e5e09de00060e38b067dc09ad4e`。
- Xvfb での反復時の入力一覧の SHA-256 は `19268f52f8286958c7d8bd927642a584da399a6355e1a4909f69e2a70d0ca8e9`。言語リンク検査のみを変更した後でも同じ実行ファイルであることを確認した。
- 最後の画像は設定クリック時の画像の別名なので、内容は同じになる。

| 大型の出力 | サイズ（バイト） | SHA-256 |
| --- | ---: | --- |
| `kdv-storybook-window-sidebar-large-smoke-file-hover.png` | 426701 | `47620a53ef66f5c9bf454bf09efdb2939ba9495eded6898a7fe5ca35442ced8b` |
| `kdv-storybook-window-sidebar-large-smoke-file-click.png` | 299370 | `ad36bda9b2e8710c3bdded45edbaecac841f12e8bf1d1bc062b7386630369549` |
| `kdv-storybook-window-sidebar-large-smoke-settings-hover.png` | 299380 | `d4704d09a4cc18048f3e0b9f639b178d7bf718f452d58e0e6d971f4d3a06ec76` |
| `kdv-storybook-window-sidebar-large-smoke-settings-click.png` | 299312 | `5fc230cfe931f017459775b39471e0f3b3cc2128901385dd49817d9252ea4f28` |
| `kdv-storybook-window-sidebar-large-smoke.png` | 299312 | `5fc230cfe931f017459775b39471e0f3b3cc2128901385dd49817d9252ea4f28` |
