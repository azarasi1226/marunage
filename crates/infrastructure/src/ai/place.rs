//! このPCのどこに、Claude Codeが入っているか。
use application::AiState;
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Claude Codeのある場所
#[derive(Clone)]
pub enum Place {
    /// そのまま起動できる
    Here(PathBuf),
    /// WSLの中にある
    Wsl,
}

impl Place {
    /// ログインしてあるものを探す。なければ、その理由
    pub fn find() -> (Option<Self>, AiState) {
        let here = native().map(|program| {
            let state = state_here(&program);
            (Some(Self::Here(program)), state)
        });
        match here {
            Some((place, AiState::Ready)) => (place, AiState::Ready),
            _ => match state_in_wsl() {
                AiState::Ready => (Some(Self::Wsl), AiState::Ready),
                AiState::LoggedOut => (None, AiState::LoggedOut),
                AiState::Missing => (None, here.map_or(AiState::Missing, |(_, state)| state)),
            },
        }
    }
}

/// 黒い画面を出さずに起動する
pub fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn native() -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) { &["claude.exe", "claude.cmd"] } else { &["claude"] };
    let path = std::env::var_os("PATH").unwrap_or_default();
    let home = std::env::home_dir().map(|h| h.join(".local").join("bin"));
    // Macの画面から開いたソフトには、ターミナルのPATHが届かない
    let brew: &[&str] = if cfg!(target_os = "macos") { &["/opt/homebrew/bin", "/usr/local/bin"] } else { &[] };
    let folders = home.into_iter().chain(std::env::split_paths(&path)).chain(brew.iter().map(PathBuf::from));
    folders.flat_map(|dir| names.iter().map(move |n| dir.join(n))).find(|p| p.is_file())
}

/// Claude Codeを起動する。隣にあるNode.jsで動く入れ方もあるので、そこも探させる
pub fn beside(program: &Path) -> Command {
    let mut command = quiet(program);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let near = program.parent().map(Path::to_path_buf).into_iter().chain(std::env::split_paths(&path));
    if let Ok(path) = std::env::join_paths(near) {
        command.env("PATH", path);
    }
    command
}

/// 終わり方だけを見る。出てくる文字には本人のメールアドレスなどがあるので、受け取らない
fn code(command: &mut Command) -> Option<i32> {
    let status = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    status.ok().and_then(|s| s.code())
}

/// ログインしていれば0で終わる
fn state_here(program: &Path) -> AiState {
    match code(beside(program).args(["auth", "status"])) {
        Some(0) => AiState::Ready,
        Some(_) => AiState::LoggedOut,
        None => AiState::Missing,
    }
}

fn state_in_wsl() -> AiState {
    if !cfg!(windows) {
        return AiState::Missing;
    }
    // WSLがないときの終わり方と区別できるように、番号を決めておく
    let look = "export PATH=\"$HOME/.local/bin:$PATH\"; command -v claude || exit 40; claude auth status || exit 41";
    match code(quiet("wsl.exe").args(["-e", "bash", "-lc", look])) {
        Some(0) => AiState::Ready,
        Some(41) => AiState::LoggedOut,
        _ => AiState::Missing,
    }
}

/// Windowsのファイルの場所を、WSLの中での場所にする
pub fn in_wsl(path: &str) -> String {
    let path = path.trim_start_matches(r"\\?\").replace('\\', "/");
    let shared = path.trim_start_matches("UNC").trim_start_matches('/');
    for host in ["wsl.localhost/", "wsl$/"] {
        // wsl.localhost/Ubuntu/home/... の形
        if let Some((_, rest)) = shared.strip_prefix(host).and_then(|s| s.split_once('/')) {
            return format!("/{rest}");
        }
    }
    match path.split_once(':') {
        Some((drive, rest)) => format!("/mnt/{}{rest}", drive.to_lowercase()),
        None => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_changed_for_wsl() {
        assert_eq!(in_wsl(r"C:\Users\a b\m.exe"), "/mnt/c/Users/a b/m.exe");
        assert_eq!(in_wsl(r"\\?\C:\m.exe"), "/mnt/c/m.exe");
        assert_eq!(in_wsl(r"\\wsl.localhost\Ubuntu\home\m.exe"), "/home/m.exe");
        assert_eq!(in_wsl(r"\\?\UNC\wsl$\Ubuntu\home\m.exe"), "/home/m.exe");
    }
}
