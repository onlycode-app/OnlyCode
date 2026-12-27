use std::io;

static CONTENTS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/packs.bin"));
static INDEX: &[(&str, usize, usize)] = include!(concat!(env!("OUT_DIR"), "/packs.rs"));

pub fn paths() -> impl Iterator<Item = &'static str> {
    INDEX.iter().map(|(path, ..)| *path)
}

pub fn read(path: &str) -> io::Result<&'static [u8]> {
    let found = INDEX.binary_search_by_key(&path, |(path, ..)| path);
    let missing = |_| io::Error::new(io::ErrorKind::NotFound, format!("Missing icon file {path}"));
    let (_, start, end) = INDEX[found.map_err(missing)?];
    Ok(&CONTENTS[start..end])
}
