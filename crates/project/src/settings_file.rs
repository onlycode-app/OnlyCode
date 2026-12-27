use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Serialize, de::DeserializeOwned};

pub struct SettingsFile {
    path: PathBuf,
}

impl SettingsFile {
    pub fn new(folder: &Path, name: &str) -> Self {
        Self {
            path: folder.join(name),
        }
    }

    pub fn read<T: DeserializeOwned>(&self) -> io::Result<Option<T>> {
        let value = match fs::read(&self.path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            content => content.and_then(|content| Ok(serde_json::from_slice(&content)?)),
        };
        value.map(Some).map_err(|error| self.explain("read", error))
    }

    pub fn save(&self, value: &impl Serialize) -> io::Result<()> {
        let result = self.write(value);
        result.map_err(|error| self.explain("save", error))
    }

    fn write(&self, value: &impl Serialize) -> io::Result<()> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        let unfinished = self.path.with_extension("json.new");
        fs::write(&unfinished, serde_json::to_vec_pretty(value)?)?;
        fs::rename(unfinished, &self.path)
    }

    fn explain(&self, action: &str, error: io::Error) -> io::Error {
        let message = format!("Cannot {action} {}: {error}", self.path.display());
        io::Error::new(error.kind(), message)
    }
}
