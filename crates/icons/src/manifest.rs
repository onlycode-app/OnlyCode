use std::io;

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub default: Rule,
    pub default_folder: Rule,
    pub files: Vec<Rule>,
    pub folders: Vec<Rule>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub icon: String,
    pub open: Option<String>,
    #[serde(default)]
    pub names: Vec<String>,
    #[serde(default)]
    pub prefixes: Vec<String>,
    #[serde(default)]
    pub suffixes: Vec<String>,
}

impl Manifest {
    pub fn parse(json: &[u8]) -> io::Result<Self> {
        Ok(serde_json::from_slice(json)?)
    }
}

impl Rule {
    pub fn icons(&self) -> impl Iterator<Item = &String> {
        [&self.icon].into_iter().chain(&self.open)
    }
}
