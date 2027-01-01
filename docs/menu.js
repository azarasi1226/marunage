// 左のメニュー。ページを足すときは、ここに1行足す
const MENU = [
  ["", [["index", "コンセプト"], ["features", "機能の一覧"], ["language", "ユビキタス言語"], ["ideas", "アイデア・TODO"]]],
  ["マーケティング", [["marketing/plan", "売り方"], ["marketing/characters", "キャラクター"], ["marketing/comic", "漫画の描き方"], ["marketing/rivals", "ほかのソフトとの比較"]]],
  ["機能", [
    ["features/basics", "画面の基本"],
    ["features/journal", "仕訳"],
    ["features/review", "承認待ち"],
    ["features/import", "AIまるなげ"],
    ["features/mistakes", "ミスチェック"],
    ["features/books", "帳簿と決算書"],
    ["features/closing", "年を締める"],
    ["features/chat", "チャット"],
    ["features/ai", "AI連携"],
    ["features/settings", "設定"],
    ["features/backup", "バックアップ"],
    ["features/editing", "直すときの決まり"],
  ]],
  ["会計", [["accounting/rules", "会計の決まり"], ["accounting/records", "優良な電子帳簿"]]],
  ["技術", [
    ["tech/choices", "技術選定"],
    ["tech/architecture", "コードの構成"],
    ["tech/domain", "ドメインモデル"],
    ["tech/data-format", "データの残し方"],
    ["tech/er", "ER図"],
    ["tech/mcp", "AIに渡す操作"],
    ["tech/ai-models", "AIモデルの試験"],
  ]],
];
// どのフォルダのページからでも開けるように、このファイルのある場所から数える
const root = new URL(".", document.currentScript.src).href;
const here = location.href.split(/[?#]/)[0].replace(root, "").replace(".html", "") || "index";
const links = pages => pages.map(([file, name]) => `<a href="${root}${file}.html"${file === here ? ' aria-current="page"' : ""}>${name}</a>`).join("");
const nav = document.createElement("nav");
nav.innerHTML = `<details><summary>メニュー</summary><div>` + MENU.map(([name, pages]) => name ? `<b>${name}</b><div>${links(pages)}</div>` : links(pages)).join("") + `</div></details>`;
document.body.prepend(nav);
const details = nav.firstChild, wide = matchMedia("(min-width:900px)");
const fit = () => { details.open = wide.matches; };
wide.addEventListener("change", fit);
fit();
