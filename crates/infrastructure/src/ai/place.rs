//! このPCのどこに、Claude Codeが入っているか。
use std::{
    path::PathBuf,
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
    pub fn find() -> Option<Self> {
        native().map(Self::Here).or_else(|| in_wsl_found().then_some(Self::Wsl))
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

fn in_wsl_found() -> bool {
    let look = "export PATH=\"$HOME/.local/bin:$PATH\"; command -v claude";
    let mut command = quiet("wsl.exe");
    command.args(["-e", "bash", "-lc", look]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    cfg!(windows) && command.status().is_ok_and(|s| s.success())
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
