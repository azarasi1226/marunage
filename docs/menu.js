// 左のメニュー。ページを足すときは、ここに1行足す
const MENU = [
  ["", [["index", "全体"], ["progress", "進み具合"]]],
  ["機能", [
    ["journal", "仕訳"],
    ["review", "承認待ち"],
    ["import", "AIまるなげ"],
    ["mistakes", "ミスチェック"],
    ["books", "帳簿と決算書"],
    ["closing", "年を締める"],
    ["chat", "チャット"],
    ["ai", "AI連携"],
    ["settings", "設定"],
    ["backup", "バックアップ"],
    ["editing", "直すときの決まり"],
  ]],
  ["会計", [["accounting", "会計の決まり"], ["records", "優良な電子帳簿"]]],
  ["技術", [
    ["tech", "技術選定"],
    ["architecture", "コードの構成"],
    ["domain", "ドメインモデル"],
    ["data-format", "データの残し方"],
    ["er", "ER図"],
    ["mcp", "AIに渡す操作"],
    ["ai-models", "AIモデルの試験"],
  ]],
];
const here = location.pathname.split("/").pop().replace(".html", "") || "index";
const links = pages => pages.map(([file, name]) => `<a href="${file}.html"${file === here ? ' aria-current="page"' : ""}>${name}</a>`).join("");
const nav = document.createElement("nav");
nav.innerHTML = `<details><summary>メニュー</summary><div>` + MENU.map(([name, pages]) => name ? `<b>${name}</b><div>${links(pages)}</div>` : links(pages)).join("") + `</div></details>`;
document.body.prepend(nav);
const details = nav.firstChild, wide = matchMedia("(min-width:900px)");
const fit = () => { details.open = wide.matches; };
wide.addEventListener("change", fit);
fit();
