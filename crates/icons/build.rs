use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

const PACKS: &str = "../../assets/icons/files";

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed={PACKS}");
    let mut paths = pack_files()?;
    paths.sort();

    let mut contents = Vec::new();
    let mut index = Vec::new();
    for path in paths {
        let start = contents.len();
        contents.extend(fs::read(Path::new(PACKS).join(&path))?);
        index.push((path, start, contents.len()));
    }
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    fs::write(output.join("packs.bin"), contents)?;
    fs::write(output.join("packs.rs"), format!("&{index:?}"))
}

fn pack_files() -> io::Result<Vec<String>> {
    let mut paths = Vec::new();
    for pack in names(Path::new(PACKS))? {
        let folder = Path::new(PACKS).join(&pack);
        if !folder.join("pack.json").is_file() {
            continue;
        }
        paths.push(format!("{pack}/pack.json"));
        let svgs = names(&folder.join("svg"))?.into_iter();
        let svgs = svgs.filter(|name| name.ends_with(".svg"));
        paths.extend(svgs.map(|name| format!("{pack}/svg/{name}")));
    }
    Ok(paths)
}

fn names(folder: &Path) -> io::Result<Vec<String>> {
    fs::read_dir(folder)?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect()
}
