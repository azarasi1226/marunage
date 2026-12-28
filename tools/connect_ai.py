"""Claude CodeとCodexから帳簿を使えるようにする。 実行: mise run connect

ビルドした場所のexeをそのまま使うと、AIが動いている間は作り直せない。別の場所へ写したものを登録する。
"""
import pathlib, shutil, subprocess
ROOT = pathlib.Path(__file__).parent.parent
EXE = "marunage-mcp.exe"

local = subprocess.run(["cmd.exe", "/c", "echo %LOCALAPPDATA%"], cwd="/mnt/c", capture_output=True, check=True)
local = subprocess.check_output(["wslpath", local.stdout.decode("cp932").strip()], text=True).strip()
to = pathlib.Path(local) / "marunage" / EXE
to.parent.mkdir(exist_ok=True)
try:
    shutil.copyfile(ROOT / "target/x86_64-pc-windows-msvc/release" / EXE, to)
except PermissionError:
    raise SystemExit("AIが使っている最中です。Claude CodeやCodexを閉じてから、もう一度実行してください")

ADD = {
    "claude": ["mcp", "add", "--scope", "user", "marunage", "--", str(to)],
    "codex": ["mcp", "add", "marunage", "--", str(to)],
}
found = [ai for ai in ADD if shutil.which(ai)]
if not found:
    raise SystemExit("Claude CodeもCodexも見つかりません")
for ai in found:
    known = subprocess.run([ai, "mcp", "get", "marunage"], capture_output=True).returncode == 0
    if not known:
        subprocess.run([ai, *ADD[ai]], check=True)
    print(f"{ai}: つながりました")
