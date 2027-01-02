"""ドキュメントに載せる画面の画像を、モックから撮り直す。データは架空。名前を渡すと、それだけを撮る。"""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MOCK = ROOT / "target/x86_64-pc-windows-msvc/release/examples/mock.exe"
OUT = ROOT / "docs/features/images"

# 画像の名前、モックに渡す引数(crates/presentation/examples/mock の main.rs と scene.rs)、切り取る場所(左 上 幅 高さ。空なら全部)
SHOTS = [
    ("menu", "0 0 0 0 -1 1", "0 0 217 340"),
    ("account-select", "1 0 0 0 2 1 click=400,316", "252 274 592 504"),
    ("held", "1 0 0 0 2 1 click=560,237 type=(ロゴ) click=100,262", "217 152 974 372"),
    ("toast", "1 0 0 0 2 1 click=280,429", "217 650 974 130"),
    ("journal", "1 0 0 0 -1 1", ""),
    ("journal-blank", "1 0 0 0 -1 1 blank", "217 325 974 185"),
    ("journal-search", "1 0 0 0 -1 1 search=旅費交通費　SUICA", "217 0 974 230"),
    ("journal-month", "1 0 0 0 -1 1 0 1 0 1 click=880,28", "650 0 541 200"),
    ("journal-account", "1 0 0 0 -1 1 click=1010,28", "630 0 610 370"),
    ("journal-new", "1 0 0 0 -1 1 click=1127,28", "217 0 974 300"),
    ("journal-need", "1 0 0 0 -1 1 click=1127,28 type=0613 click=1128,256", "217 0 974 300"),
    ("journal-edit", "1 0 0 0 2 1", "217 152 974 372"),
    ("auto-opening", "1 0 0 0 -1 1 wheel=-3000 wheel=-3000 click=400,720 wheel=-3000", "217 618 974 144"),
    ("auto-carry", "1 0 0 0 -1 1 0 1 0 1 wheel=-3000 wheel=-3000 click=400,720 wheel=-3000", "217 618 974 144"),
    ("auto-share", "1 0 0 0 -1 1 click=400,130 click=400,290", "217 262 974 114"),
    ("auto-stock", "1 0 0 0 -1 1 click=400,130 click=400,235", "217 150 974 170"),
    ("journal-carry", "1 0 0 0 -1 1 0 1 0 1 wheel=-3000 wheel=-3000", "217 560 974 220"),
    ("review", "0 0 0 0 -1 1 0", ""),
    ("review-tabs", "0 0 0 0 -1 1 0", "217 0 974 56"),
    ("review-many", "0 0 0 0 -1 1 3 many", "217 0 974 56"),
    ("review-need", "0 0 0 0 -1 1 0 papers", "217 60 974 590"),
    ("money-business", "0 0 0 0 -1 1 0 papers", "240 138 926 42"),
    ("money-own", "0 0 0 0 -1 1 0 papers", "240 380 926 42"),
    ("need-all", "0 0 0 0 -1 1 0 papers wheel=-3000", "710 383 446 236"),
    ("need-wrong", "0 0 0 0 -1 1 0 papers wheel=-3000 click=423,183 type=0631 click=930,465", "253 145 446 236"),
    ("need-gap", "0 0 0 0 -1 1 0 rare", "253 424 446 250"),
    ("need-alien", "0 0 0 0 -1 1 0 rare wheel=-3000", "253 370 446 250"),
    ("review-twin", "0 0 0 0 -1 1 0 special", "253 179 446 250"),
    ("review-twins", "0 0 0 0 -1 1 0 twins", "710 179 446 360"),
    ("review-pile", "0 0 0 0 -1 1 0 pile", "253 179 446 300"),
    ("review-pile-open", "0 0 0 0 -1 1 0 pile click=600,418", "253 179 904 264"),
    ("need-same", "0 0 0 0 -1 1 0 special wheel=-3000", "253 370 446 250"),
    ("review-add", "0 0 0 0 -1 1 0 wheel=-618", "217 70 974 525"),
    ("review-change", "0 0 0 0 -1 1 2", "217 60 974 590"),
    ("review-delete", "0 0 0 0 -1 1 0 wheel=-3000", "217 365 974 335"),
    ("review-bundle", "0 0 0 0 -1 1 1 click=475,240", "217 60 974 640"),
    ("review-edit", "0 0 0 0 -1 1 2 click=924,460", "217 392 974 280"),
    ("review-approve", "0 0 0 0 -1 1 0", "217 716 974 64"),
    ("review-reject", "0 0 0 0 -1 1 2 click=813,28", "217 650 974 130"),
    ("source", "4 0 0 0 -1 1", ""),
    ("source-wallet", "4 0 0 0 -1 1 click=1030,440", "640 370 600 315"),
    ("source-files", "4 0 0 0 -1 1", "217 370 974 215"),
    ("source-receipts", "4 0 0 0 -1 1", "217 216 974 155"),
    ("mistakes", "2 0 0 0 -1 1", ""),
    ("mistakes-typos", "2 0 0 0 -1 1", "217 70 974 180"),
    ("mistakes-doubles", "2 0 0 0 -1 1", "217 286 974 146"),
    ("mistakes-missing", "2 0 0 0 -1 1", "217 470 974 306"),
    ("mistakes-month", "2 0 0 0 -1 1 click=718,630", "217 600 974 106"),
    ("mistakes-kept", "2 0 0 0 -1 1 click=382,28", "217 0 974 440"),
    ("mistakes-undo", "2 0 0 0 -1 1 click=1095,144", "217 650 974 130"),
    ("books", "3 0 0 0 -1 1", ""),
    ("books-stock", "3 0 0 0 -1 1", "217 142 974 176"),
    ("books-balance", "3 1 0 0 -1 1", "217 54 974 346"),
    ("books-ledger", "3 2 0 0 -1 1 click=490,88 click=526,204", "217 54 974 420"),
    ("books-pdf", "3 0 0 0 -1 1 click=1127,28", ""),
    ("closing", "6 0 0 0 -1 1", ""),
    ("closing-ready", "6 0 0 0 -1 1 0 1 0 0 1", "217 0 690 186"),
    ("closing-closed", "6 0 0 0 -1 1 0 1 0 0 1 click=800,130", "217 0 974 130"),
    ("closing-behind", "3 0 0 0 -1 1 0 1 0 1", "217 0 974 104"),
    ("closing-pdf", "3 0 0 0 -1 1 0 1 0 1 click=1127,76", "350 300 540 180"),
    ("chat", "1 0 1 0 -1 1", ""),
    ("chat-panel", "1 0 1 0 -1 1", "900 0 340 400"),
    ("chat-history", "1 0 1 0 -1 1 click=1156,24", "900 0 340 220"),
    ("chat-off", "1 0 1 0 -1 1 0 0 click=1216,24", "900 260 340 520"),
    ("ai", "5 3 0 0 -1 1", "217 0 1023 500"),
    ("ai-menu", "1 0 0 0 -1 1 0 0", "0 0 217 340"),
    ("ai-connect", "5 3 0 0 -1 1 unlinked click=1170,93", "350 255 540 270"),
    ("opening", "5 0 0 0 -1 1", "217 0 1023 377"),
    ("accounts", "5 1 0 0 -1 1", "217 0 1023 470"),
    ("accounts-edit", "5 1 0 0 -1 1 click=302,442", "217 300 1023 300"),
    ("ratio", "5 2 0 0 -1 1", "217 0 1023 265"),
    ("theme", "5 5 0 0 -1 1", "217 0 1023 150"),
    ("backup", "5 4 0 0 -1 1", ""),
    ("backup-history", "5 4 0 0 -1 1", "217 128 1023 270"),
    ("backup-restore", "5 4 0 0 -1 1 click=1061,102", "350 245 540 290"),
]


def windows(path: Path) -> str:
    return subprocess.run(["wslpath", "-w", path], check=True, capture_output=True, text=True).stdout.strip()


def main() -> None:
    OUT.mkdir(exist_ok=True)
    script = ["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", windows(ROOT / "tools/shots.ps1")]
    shots = [s for s in SHOTS if len(sys.argv) < 2 or s[0] in sys.argv]
    mock, folder = windows(MOCK), windows(OUT)

    def shoot(shot: tuple[str, str, str]) -> None:
        name, args, part = shot
        subprocess.run([*script, mock, f"{folder}\\{name}.png", "real " + args, part], check=True)

    with ThreadPoolExecutor(4) as pool:
        list(pool.map(shoot, shots))
    print(f"{len(shots)}枚を撮りました")


if __name__ == "__main__":
    main()
