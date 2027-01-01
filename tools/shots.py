"""ドキュメントに載せる画面の画像を、モックから撮り直す。データは架空。"""

import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MOCK = ROOT / "target/x86_64-pc-windows-msvc/release/examples/mock.exe"
OUT = ROOT / "docs/features/images"

# 画像の名前と、モックに渡す引数(crates/presentation/examples/mock/main.rs)
SHOTS = {
    "journal": "1 0 0 0 -1 1",
}


def windows(path: Path) -> str:
    return subprocess.run(["wslpath", "-w", path], check=True, capture_output=True, text=True).stdout.strip()


def main() -> None:
    OUT.mkdir(exist_ok=True)
    script = ["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", windows(ROOT / "tools/shots.ps1")]
    for name, mock in SHOTS.items():
        out = windows(OUT) + f"\\{name}.png"
        subprocess.run([*script, windows(MOCK), out, mock], check=True)
        print(f"{name}.png")


if __name__ == "__main__":
    main()
