use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

const ICONS: &str = "../../assets/icons/explorer";

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed={ICONS}");
    let mut paths = icon_files()?;
    paths.sort();

    let mut contents = Vec::new();
    let mut index = Vec::new();
    for path in paths {
        let start = contents.len();
        contents.extend(fs::read(Path::new(ICONS).join(&path))?);
        index.push((path, start, contents.len()));
    }
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    fs::write(output.join("files.bin"), contents)?;
    fs::write(output.join("files.rs"), format!("&{index:?}"))
}

fn icon_files() -> io::Result<Vec<String>> {
    let mut paths = vec!["rules.json".to_owned()];
    for entry in fs::read_dir(Path::new(ICONS).join("svgs"))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name.ends_with(".svg") {
            paths.push(format!("svgs/{name}"));
        }
    }
    Ok(paths)
}
