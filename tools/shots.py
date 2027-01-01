"""ドキュメントに載せる画面の画像を、モックから撮り直す。データは架空。"""

import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MOCK = ROOT / "target/x86_64-pc-windows-msvc/release/examples/mock.exe"
OUT = ROOT / "docs/features/images"

# 画像の名前、モックに渡す引数(crates/presentation/examples/mock/main.rs)、切り取る場所(左 上 幅 高さ。空なら全部)
SHOTS = [
    ("journal", "1 0 0 0 -1 1", ""),
    ("journal-search", "1 0 0 0 -1 1 6月分", "217 0 974 340"),
    ("journal-edit", "1 0 0 0 2 1", "217 152 974 372"),
]


def windows(path: Path) -> str:
    return subprocess.run(["wslpath", "-w", path], check=True, capture_output=True, text=True).stdout.strip()


def main() -> None:
    OUT.mkdir(exist_ok=True)
    script = ["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", windows(ROOT / "tools/shots.ps1")]
    for name, mock, part in SHOTS:
        out = windows(OUT) + f"\\{name}.png"
        subprocess.run([*script, windows(MOCK), out, mock, part], check=True)
        print(f"{name}.png")


if __name__ == "__main__":
    main()
