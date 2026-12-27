use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

const FILE_NAME: &str = "projects.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedProject {
    pub name: String,
    pub folders: Vec<PathBuf>,
    #[serde(default)]
    pub chats: Vec<Chat>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chat {
    pub title: String,
}

pub struct Library {
    file: PathBuf,
}

impl Library {
    pub fn new(folder: &Path) -> Self {
        Self {
            file: folder.join(FILE_NAME),
        }
    }

    pub fn of_user() -> Option<Self> {
        settings_folder().map(|folder| Self::new(&folder))
    }

    pub fn read(&self) -> io::Result<Vec<SavedProject>> {
        let projects = match fs::read(&self.file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            content => content.and_then(|content| Ok(serde_json::from_slice(&content)?)),
        };
        projects.map_err(|error| self.explain("read", error))
    }

    pub fn add(&self, project: SavedProject) -> io::Result<Vec<SavedProject>> {
        let mut projects = self.read()?;
        if projects.iter().any(|saved| saved.name == project.name) {
            let message = format!("A project named {} already exists.", project.name);
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, message));
        }
        projects.push(project);
        self.save(projects)
    }

    pub fn add_chat(&self, project: &str) -> io::Result<Vec<SavedProject>> {
        let mut projects = self.read()?;
        let mut saved = projects.iter_mut();
        let project = saved
            .find(|saved| saved.name == project)
            .ok_or_else(|| io::Error::other(format!("The project {project} is not saved.")))?;
        let title = "New chat".to_owned();
        project.chats.insert(0, Chat { title });
        self.save(projects)
    }

    fn save(&self, projects: Vec<SavedProject>) -> io::Result<Vec<SavedProject>> {
        let result = self.write(&projects);
        result.map_err(|error| self.explain("save", error))?;
        Ok(projects)
    }

    fn write(&self, projects: &[SavedProject]) -> io::Result<()> {
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        let unfinished = self.file.with_extension("json.new");
        fs::write(&unfinished, serde_json::to_vec_pretty(projects)?)?;
        fs::rename(unfinished, &self.file)
    }

    fn explain(&self, action: &str, error: io::Error) -> io::Error {
        let message = format!("Cannot {action} {}: {error}", self.file.display());
        io::Error::new(error.kind(), message)
    }
}

#[cfg(target_os = "macos")]
fn settings_folder() -> Option<PathBuf> {
    Some(env::home_dir()?.join("Library/Application Support/OnlyCode"))
}

#[cfg(target_os = "windows")]
fn settings_folder() -> Option<PathBuf> {
    Some(PathBuf::from(env::var_os("APPDATA")?).join("OnlyCode"))
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn settings_folder() -> Option<PathBuf> {
    let configured = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let folder = configured.filter(|folder| folder.is_absolute());
    Some(
        folder
            .or_else(|| Some(env::home_dir()?.join(".config")))?
            .join("onlycode"),
    )
}
