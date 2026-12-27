use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::directory::cannot_read;

pub const MAX_SIZE: u64 = 5 * 1024 * 1024;

#[derive(Clone)]
pub struct File {
    pub path: PathBuf,
    pub text: String,
    saved: String,
}

impl File {
    pub fn read(path: &Path) -> io::Result<Self> {
        let text = read_text(path).map_err(|error| cannot_read(path, error))?;
        Ok(Self {
            path: path.to_path_buf(),
            saved: text.clone(),
            text,
        })
    }

    pub fn lines(&self) -> impl Iterator<Item = &str> {
        let lines = self.text.split('\n');
        lines.map(|line| line.strip_suffix('\r').unwrap_or(line))
    }

    pub fn is_saved(&self) -> bool {
        self.text == self.saved
    }

    pub fn save(&mut self) -> io::Result<()> {
        fs::write(&self.path, &self.text).map_err(|error| {
            let message = format!("Cannot save {}: {error}", self.path.display());
            io::Error::new(error.kind(), message)
        })?;
        self.saved.clone_from(&self.text);
        Ok(())
    }
}

pub fn read_text(path: &Path) -> io::Result<String> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(io::Error::other("it is not a regular file"));
    }
    if metadata.len() > MAX_SIZE {
        return Err(io::Error::other("it is larger than 5 MB"));
    }
    decode(fs::read(path)?)
}

pub fn decode(content: Vec<u8>) -> io::Result<String> {
    String::from_utf8(content).map_err(|_| io::Error::other("it is not a text file"))
}
