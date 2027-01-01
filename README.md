# まるなげ会計

個人事業主のための青色申告ソフトです。明細や領収書を入れるとAIが仕訳の下書きを作り、ユーザーが承認すると帳簿に載ります。

> [!NOTE]
> 作っている途中です。

考え方、機能、設計は [docs/](docs/) にあります。`docs/index.html` をブラウザで開いてください。

## フォルダ

| 場所 | 中身 |
| --- | --- |
| [crates/](crates/) | ソフト本体(Rust) |
| [docs/](docs/) | ドキュメント |
| [sites/product/](sites/product/) | まるなげ会計を紹介するサイト(これから作る) |
| [sites/freelance/](sites/freelance/) | フリーランスを支援するサイト(これから作る) |
| [tools/](tools/) | 開発用のスクリプト |

## 動かし方

Windowsでは、WSLで実行します。画面はWindowsに出ます。

```sh
mise install     # 最初の1回だけ
mise run app     # ソフトを起動する
mise run live    # 画面のモックを開く。画面ファイルを直すとその場で変わる
mise run test    # テスト
```

Macでは、次のように実行します。起動して帳簿を開くところまで確かめています。

```sh
cargo build --release -p bootstrap
cargo run --release -p bootstrap --bin marunage
```

## 税務について

税務相談や申告の代行をするソフトではありません。申告の内容は、ご自身または税理士が確認してください。

## ライセンス

未定です。
