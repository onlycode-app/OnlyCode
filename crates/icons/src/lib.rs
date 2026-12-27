mod manifest;
mod packs;
mod rules;
mod style;

use std::{
    collections::{HashMap, HashSet},
    io,
    path::Path,
};

use manifest::Manifest;
use packs::read;
pub use style::Color;
use style::{Style, StyleRules};

const MANIFEST: &str = "pack.json";

pub struct Icon<'a> {
    pub name: &'a str,
    pub svg: &'a [u8],
    pub color: Color,
}

pub struct IconPack {
    name: String,
    default: Style,
    default_folder: Option<Style>,
    files: StyleRules,
    folders: StyleRules,
    svgs: HashMap<String, &'static [u8]>,
}

impl IconPack {
    pub fn available() -> Vec<String> {
        packs::paths()
            .filter_map(|path| Some(path.strip_suffix(MANIFEST)?.strip_suffix('/')?.to_owned()))
            .collect()
    }

    pub fn load(name: &str) -> io::Result<Self> {
        let manifest = Manifest::parse(read(&format!("{name}/{MANIFEST}"))?)?;
        let default = Style::new(&manifest.default, &manifest)?;
        let default_folder = manifest.default_folder.as_ref();
        let default_folder = default_folder.map(|rule| Style::new(rule, &manifest));
        let default_folder = default_folder.transpose()?;
        let files = StyleRules::new(&manifest.files, &manifest)?;
        let folders = StyleRules::new(&manifest.folders, &manifest)?;
        let styles = files.styles.iter().chain(&folders.styles);
        let styles = styles.chain([&default]).chain(&default_folder);
        Ok(Self {
            name: name.to_owned(),
            svgs: load_svgs(name, styles)?,
            default,
            default_folder,
            files,
            folders,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn file_icon(&self, path: &Path) -> Icon<'_> {
        let style = self.files.find(path).unwrap_or(&self.default);
        self.icon(&style.icon, style.color)
    }

    pub fn folder_icon(&self, path: &Path, is_open: bool) -> Option<Icon<'_>> {
        let style = self.folders.find(path).or(self.default_folder.as_ref())?;
        let open = style.open.as_ref().filter(|_| is_open);
        Some(self.icon(open.unwrap_or(&style.icon), style.color))
    }

    fn icon<'a>(&'a self, name: &'a str, color: Color) -> Icon<'a> {
        Icon {
            name,
            svg: self.svgs[name],
            color,
        }
    }
}

fn load_svgs<'a>(
    pack: &str,
    styles: impl Iterator<Item = &'a Style>,
) -> io::Result<HashMap<String, &'static [u8]>> {
    let icons: HashSet<&String> = styles.flat_map(Style::icons).collect();
    let svgs = icons.into_iter().map(|icon| {
        let svg = read(&format!("{pack}/svg/{icon}.svg"))?;
        Ok((icon.clone(), svg))
    });
    svgs.collect()
}

#[cfg(test)]
mod tests;
