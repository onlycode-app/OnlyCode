use std::{
    collections::HashSet,
    ffi::OsStr,
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
};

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

pub fn execute(
    directory: &Path,
    arguments: &[impl AsRef<OsStr>],
    input: &str,
) -> io::Result<String> {
    let mut child = git()
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_EDITOR", "true")
        .arg("-C")
        .arg(directory)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input.as_bytes()).ok();
    }
    let output = child.wait_with_output()?;
    let text = String::from_utf8_lossy(&output.stdout);
    if output.status.success() {
        return Ok(text.into_owned());
    }
    let errors = String::from_utf8_lossy(&output.stderr);
    Err(io::Error::other(explain(&errors, &text)))
}

fn explain(errors: &str, text: &str) -> String {
    let source = if errors.trim().is_empty() {
        text
    } else {
        errors
    };
    let lines = source.lines().filter(|line| !line.starts_with("hint:"));
    let lines: Vec<_> = lines
        .map(|line| line.trim_start_matches("fatal: "))
        .map(|line| line.trim_start_matches("error: "))
        .collect();
    lines.join("\n").trim().to_owned()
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
