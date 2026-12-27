mod branches;
mod commands;
mod diffs;
mod projects;
mod reverts;
mod reviews;
mod staging;
mod watching;

use super::*;
use std::{fs, process};
use tempfile::TempDir;

fn sample_folder() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir_all(folder.path().join("src/ui")).unwrap();
    fs::create_dir(folder.path().join(".git")).unwrap();
    for file in [
        "B.txt",
        "a.txt",
        ".DS_Store",
        "src/main.rs",
        "src/ui/mod.rs",
    ] {
        fs::write(folder.path().join(file), "").unwrap();
    }
    folder
}

fn git(folder: &TempDir, arguments: &[&str]) {
    assert!(try_git(folder, arguments), "git {arguments:?} failed");
}

fn try_git(folder: &TempDir, arguments: &[&str]) -> bool {
    let mut command = process::Command::new("git");
    command.arg("-C").arg(folder.path());
    for setting in ["user.name=a", "user.email=a", "commit.gpgsign=false"] {
        command.args(["-c", setting]);
    }
    command.args(arguments).output().unwrap().status.success()
}

fn changed_files(project: &Project) -> Vec<String> {
    let files = Changes::read(project.folders()).read_files(Whitespace::Compared, &[]);
    let files = files.iter().map(|file| project.relative(&file.path));
    files
        .map(|path| path.unwrap().to_string_lossy().replace('\\', "/"))
        .collect()
}

fn names(project: &Project) -> Vec<(&str, usize)> {
    let entries = project.entries().iter();
    entries.map(|e| (e.name.as_str(), e.depth)).collect()
}

#[test]
fn lists_and_toggles_entries() {
    let folder = sample_folder();
    let mut project = Project::open(folder.path()).unwrap();
    let collapsed = [("src", 0), ("a.txt", 0), ("B.txt", 0)];
    assert_eq!(names(&project), collapsed);

    project.toggle_directory(1).unwrap();
    project.toggle_directory(99).unwrap();
    assert_eq!(names(&project), collapsed);

    project.toggle_directory(0).unwrap();
    project.toggle_directory(1).unwrap();
    assert_eq!(
        names(&project),
        [
            ("src", 0),
            ("ui", 1),
            ("mod.rs", 2),
            ("main.rs", 1),
            ("a.txt", 0),
            ("B.txt", 0)
        ]
    );

    project.toggle_directory(0).unwrap();
    assert_eq!(names(&project), collapsed);

    let source = Project::open(&folder.path().join("src/ui/..")).unwrap();
    assert_eq!(source.name(), "src");

    git(&folder, &["init"]);
    git(&folder, &["add", "a.txt", "src/ui/mod.rs"]);
    let mut project = Project::open(folder.path()).unwrap();
    assert_eq!(names(&project), [("src", 0), ("a.txt", 0)]);
    project.toggle_directory(0).unwrap();
    assert_eq!(names(&project), [("src", 0), ("ui", 1), ("a.txt", 0)]);

    git(&folder, &["add", "src/main.rs"]);
    project.toggle_directory(0).unwrap();
    project.toggle_directory(0).unwrap();
    assert_eq!(
        names(&project),
        [("src", 0), ("ui", 1), ("main.rs", 1), ("a.txt", 0)]
    );
}

#[cfg(unix)]
#[test]
fn expands_linked_directories() {
    let folder = sample_folder();
    let link = folder.path().join("src/ui/link");
    std::os::unix::fs::symlink(folder.path().join("src"), link).unwrap();
    let mut project = Project::open(&folder.path().join("src/ui")).unwrap();
    project.toggle_directory(0).unwrap();
    assert_eq!(
        names(&project),
        [("link", 0), ("ui", 1), ("main.rs", 1), ("mod.rs", 0)]
    );
}

#[test]
fn reports_what_it_cannot_read() {
    let folder = sample_folder();
    for name in ["B.txt", "missing"] {
        let error = Project::open(&folder.path().join(name)).err().unwrap();
        assert!(error.to_string().contains(name));
    }

    let path = folder.path().join("a.txt");
    fs::write(&path, "one\r\n\n\ttwo\n").unwrap();
    let mut file = File::read(&path).unwrap();
    assert!(file.lines().eq(["one", "", "\ttwo", ""]));
    file.path = folder.path().into();
    assert!(file.save().unwrap_err().to_string().contains("Cannot save"));
    let five_megabytes = 5 * 1024 * 1024;
    fs::write(&path, vec![b'a'; five_megabytes]).unwrap();
    assert!(File::read(&path).is_ok());
    let too_large = vec![b'a'; five_megabytes + 1];
    for (content, reason) in [(too_large, "5 MB"), (vec![0xff], "text file")] {
        fs::write(&path, content).unwrap();
        let error = File::read(&path).err().unwrap().to_string();
        assert!(error.contains("a.txt") && error.contains(reason));
    }
    let error = File::read(folder.path()).err().unwrap();
    assert!(error.to_string().contains("regular file"));

    let mut project = Project::open(folder.path()).unwrap();
    fs::remove_dir_all(folder.path().join("src")).unwrap();
    assert!(project.toggle_directory(0).is_err());
    assert!(!project.entries()[0].is_expanded);
}

#[test]
fn reports_git_changes() {
    let folder = sample_folder();
    let write = |file: &str, text: &str| fs::write(folder.path().join(file), text).unwrap();
    let project = Project::open(folder.path()).unwrap();
    assert!(changed_files(&project).is_empty());
    write(".gitignore", ".DS_Store\nB.txt\n");

    git(&folder, &["init"]);
    git(&folder, &["add", "."]);
    git(&folder, &["commit", "-m", "first"]);
    assert!(changed_files(&project).is_empty());

    write("src/new.rs", "");
    git(&folder, &["add", "src/new.rs"]);
    write("src/new.rs", "edited");
    fs::remove_file(folder.path().join("src/ui/mod.rs")).unwrap();
    write("a.txt", "edited");
    let source = Project::open(&folder.path().join("src")).unwrap();
    assert_eq!(changed_files(&source), ["new.rs", "ui/mod.rs"]);
    let changed = ["a.txt", "src/new.rs", "src/ui/mod.rs"];
    assert_eq!(changed_files(&project), changed);

    git(&folder, &["commit", "-am", "second"]);
    git(&folder, &["checkout", "-b", "other"]);
    write("a.txt", "other");
    write("both.txt", "other");
    git(&folder, &["add", "both.txt"]);
    git(&folder, &["commit", "-am", "other"]);
    git(&folder, &["checkout", "-"]);
    write("a.txt", "main");
    write("both.txt", "main");
    git(&folder, &["add", "both.txt"]);
    git(&folder, &["commit", "-am", "main"]);
    assert!(!try_git(&folder, &["merge", "other"]));
    assert_eq!(changed_files(&project), ["a.txt", "both.txt"]);
}
