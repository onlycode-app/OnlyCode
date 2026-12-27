mod manifest;
mod rules;

use std::{
    collections::{HashMap, HashSet},
    io,
    path::Path,
};

use manifest::{Manifest, Rule};
use rules::Rules;
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../assets/icons/explorer"]
#[include = "rules.json"]
#[include = "svgs/*.svg"]
struct Files;

pub struct Icon<'a> {
    pub name: &'a str,
    pub svg: &'a [u8],
}

pub struct Icons {
    default: Rule,
    default_folder: Rule,
    files: Rules,
    folders: Rules,
    svgs: HashMap<String, Vec<u8>>,
}

impl Icons {
    pub fn load() -> io::Result<Self> {
        let manifest = Manifest::parse(&read("rules.json")?)?;
        let rules = manifest.files.iter().chain(&manifest.folders);
        let rules = rules.chain([&manifest.default, &manifest.default_folder]);
        Ok(Self {
            svgs: load_svgs(rules)?,
            default: manifest.default,
            default_folder: manifest.default_folder,
            files: Rules::new(manifest.files),
            folders: Rules::new(manifest.folders),
        })
    }

    pub fn file(&self, path: &Path) -> Icon<'_> {
        self.icon(&self.files.find(path).unwrap_or(&self.default).icon)
    }

    pub fn folder(&self, path: &Path, is_open: bool) -> Icon<'_> {
        let rule = self.folders.find(path).unwrap_or(&self.default_folder);
        let open = rule.open.as_ref().filter(|_| is_open);
        self.icon(open.unwrap_or(&rule.icon))
    }

    fn icon<'a>(&'a self, name: &'a str) -> Icon<'a> {
        Icon {
            name,
            svg: &self.svgs[name],
        }
    }
}

fn load_svgs<'a>(rules: impl Iterator<Item = &'a Rule>) -> io::Result<HashMap<String, Vec<u8>>> {
    let icons: HashSet<&String> = rules.flat_map(Rule::icons).collect();
    let svgs = icons.into_iter().map(|icon| {
        let svg = read(&format!("svgs/{icon}.svg"))?;
        Ok((icon.clone(), svg))
    });
    svgs.collect()
}

fn read(path: &str) -> io::Result<Vec<u8>> {
    let missing = || io::Error::new(io::ErrorKind::NotFound, format!("Missing icon file {path}"));
    Files::get(path)
        .map(|file| file.data.into_owned())
        .ok_or_else(missing)
}

#[cfg(test)]
mod tests;
