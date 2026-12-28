"""モックを開いたまま、画面の変更をその場で映す。引数はモックにそのまま渡す。

.slint を直すと、開いている窓がその場で変わる。
.rs を直すと、作り直して開き直す。

WSLのフォルダの変更はWindowsのアプリに届かない。そのため、変更はここで見張り、
Windowsの一時フォルダへ写してモックに気づかせる。モックは画面ファイルを
「/home/...」で探すので、一時フォルダを空いているドライブに割り当て、その中で動かす。
"""

import os
import shutil
import string
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCES = [ROOT / "crates/presentation/ui/mock", ROOT / "crates/presentation/examples"]
TARGET = "x86_64-pc-windows-msvc"
OUT = ROOT / "target/live"
EXE = "marunage-live.exe"


def cmd(line):
    return subprocess.run(["cmd.exe", "/c", line], cwd="/mnt/c", capture_output=True)


def build():
    env = os.environ | {"SLINT_LIVE_PREVIEW": "1", "CARGO_TARGET_DIR": str(OUT)}
    args = ["cargo", "xwin", "build", "--release", "--target", TARGET, "-p", "presentation"]
    args += ["--example", "mock", "--features", "slint/live-preview"]
    return subprocess.run(args, cwd=ROOT, env=env).returncode == 0


def scan():
    files = (f for d in SOURCES for f in d.rglob("*") if f.suffix in (".slint", ".rs"))
    found = {}
    for f in files:
        try:
            found[f] = f.stat().st_mtime_ns
        except FileNotFoundError:
            pass  # 保存の途中
    return found


def main():
    if not build():
        return 1
    temp = cmd("echo %TEMP%").stdout.decode("cp932").strip()
    temp = subprocess.check_output(["wslpath", temp], text=True).strip()
    mirror = Path(temp) / "marunage-live"
    drive = None
    window = None

    def copy(file):
        to = mirror / file.relative_to("/")
        to.parent.mkdir(parents=True, exist_ok=True)
        try:
            shutil.copyfile(file, to)
        except FileNotFoundError:
            pass

    def close():
        # 開きかけの窓は一度では閉じないので、閉じるまで繰り返す
        while window and window.poll() is None:
            cmd(f"taskkill /F /IM {EXE}")
            try:
                window.wait(1)
            except subprocess.TimeoutExpired:
                pass

    def launch():
        # 閉じた直後は、Windowsがまだファイルをつかんでいることがある
        for left in reversed(range(20)):
            try:
                shutil.copyfile(OUT / TARGET / "release/examples/mock.exe", mirror / EXE)
                break
            except PermissionError:
                if not left:
                    raise
                time.sleep(0.25)
        line = " ".join([f"{drive} && {EXE}", *sys.argv[1:]])
        return subprocess.Popen(["cmd.exe", "/c", line], cwd="/mnt/c")

    try:
        seen = scan()
        for file in seen:
            copy(file)
        where = subprocess.check_output(["wslpath", "-w", str(mirror)], text=True).strip()
        for letter in reversed(string.ascii_uppercase[3:]):
            # 使われている文字なら失敗する
            if subprocess.run(["subst.exe", f"{letter}:", where], cwd="/mnt/c", capture_output=True).returncode == 0:
                drive = f"{letter}:"
                break
        if not drive:
            print("空いているドライブがありません")
            return 1
        window = launch()
        while True:
            time.sleep(0.2)
            now = scan()
            changed = [f for f in now if seen.get(f) != now[f]]
            seen = now
            for file in changed:
                print("変更:", file.relative_to(ROOT), flush=True)
                copy(file)
            code = window.poll()
            if code == 0:
                return 0  # 窓を閉じた
            if code is not None and not changed:
                continue  # 落ちた。次に直したときに開き直す
            if code is not None or any(f.suffix == ".rs" for f in changed):
                if build():
                    close()
                    window = launch()
    except KeyboardInterrupt:
        return 0
    finally:
        close()
        if drive:
            cmd(f"subst {drive} /D")
        shutil.rmtree(mirror, ignore_errors=True)


sys.exit(main())
