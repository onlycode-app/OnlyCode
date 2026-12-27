#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    env,
    path::{Path, PathBuf},
};

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn main() {
    let requested = env::args_os().nth(1).map(PathBuf::from);
    let default = cfg!(debug_assertions).then_some(Path::new(REPOSITORY));
    ui::run(folder_to_open(requested, default));
}

fn folder_to_open(requested: Option<PathBuf>, default: Option<&Path>) -> Option<PathBuf> {
    requested.or_else(|| default.filter(|path| path.is_dir()).map(Path::to_path_buf))
}

#[cfg(test)]
mod tests;
