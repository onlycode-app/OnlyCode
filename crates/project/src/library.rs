use std::{
    env, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{layout::SavedLayout, settings_file::SettingsFile};

const PROJECTS: &str = "projects.json";
const LAYOUT: &str = "layout.json";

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
    projects: SettingsFile,
    layout: SettingsFile,
}

impl Library {
    pub fn new(folder: &Path) -> Self {
        Self {
            projects: SettingsFile::new(folder, PROJECTS),
            layout: SettingsFile::new(folder, LAYOUT),
        }
    }

    pub fn of_user() -> Option<Self> {
        settings_folder().map(|folder| Self::new(&folder))
    }

    pub fn read(&self) -> io::Result<Vec<SavedProject>> {
        Ok(self.projects.read()?.unwrap_or_default())
    }

    pub fn read_layout(&self) -> io::Result<Option<SavedLayout>> {
        self.layout.read()
    }

    pub fn save_layout(&self, layout: &SavedLayout) -> io::Result<()> {
        self.layout.save(layout)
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
        self.projects.save(&projects)?;
        Ok(projects)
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
