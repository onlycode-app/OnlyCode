use std::{collections::HashSet, ffi::OsStr, path::Path, process::Command};

pub fn tracked_names(directory: &Path) -> Option<HashSet<String>> {
    run(directory, &["ls-files", "-z"]).map(|paths| first_names(&paths))
}

pub fn run(directory: &Path, arguments: &[impl AsRef<OsStr>]) -> Option<Vec<u8>> {
    let output = git()
        .env("GIT_OPTIONAL_LOCKS", "0")
        .arg("-C")
        .arg(directory)
        .args(arguments)
        .output()
        .ok()?;
    output.status.success().then_some(output.stdout)
}

fn git() -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new("git");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn first_names(paths: &[u8]) -> HashSet<String> {
    paths
        .split(|byte| *byte == 0)
        .filter_map(|path| path.split(|byte| *byte == b'/').next())
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect()
}
