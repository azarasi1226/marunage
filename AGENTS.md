# AIエージェントへの説明

まるなげ会計は、個人事業主のための青色申告ソフト。売りに出して、いろいろな人に使ってもらう。

## 先に読むもの

- `docs/index.html`: 何を大切にし、何を作らないか
- `docs/language.html`: ユビキタス言語。ここにある言葉で書く
- `docs/tech/architecture.html`: フォルダと、コードの置き場所の規則
- `docs/features/`: 機能ごとの仕様。直す機能のページを読む

## 守ること

- 会計の決まりと計算は `crates/domain` に書く。画面、MCP、SQLには書かない。
- 1つの機能は1つのファイルに書く。まとまりごとにフォルダを分ける。
- 科目を名前で探さない(AIの答えを科目に直すときだけは別)。
- AIが作るのは下書きまで。承認の操作をAIに渡さない。
- 分からないものは推測で埋めず、空欄にしてユーザーに決めてもらう。
- 特定の会社や銀行だけに合わせた処理やプロンプトを書かない。
- 実際の帳簿、明細、領収書、個人の情報をリポジトリに入れない。テストの店名と金額は架空にする。
- 画面の言葉は、簿記を知らない人にも伝わるものにする。要らないものは出さない。

## 確かめ方

```sh
mise run test    # テスト
mise run lint    # 整形と警告
mise run build   # Windows用のexe
```

`presentation` と `bootstrap` はWSLのLinux向けには組み立てられないので、`mise run build` で確かめる。

## ドキュメント

- HTMLで、短く書く。ページを足したら `docs/menu.js` に1行足す。
- 機能を変えたら、同じコミットで `docs/features/` のページと `docs/features.html` も直す。
- 変えたことに関わる言葉で `docs/` 全体を検索して、ほかのページの古い説明も直す。
- `crates/domain` を変えたら `docs/tech/domain.html` も直す。
- 画面の見た目を変えたら `mise run shots` で、ドキュメントの画像を撮り直す。
- `migrations` を変えたら `mise run docs` でER図を作り直す。

## サイト

- `sites/product/`: まるなげ会計を紹介するサイト
- `sites/freelance/`: フリーランスを支援するサイト

どちらもまだ空。方針は `docs/marketing/plan.html` にある。漫画を描くときは `docs/marketing/comic.html` を読む。
