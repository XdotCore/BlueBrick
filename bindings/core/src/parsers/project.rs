use std::path::{Path, PathBuf};

use thiserror::Error;
use walkdir::WalkDir;

#[derive(Error, Debug)]
pub enum ProjectError {
}

type Result<T> = std::result::Result<T, ProjectError>;

#[derive(Debug)]
pub struct ProjectSettings {
    name: String,
    version: String,
}

#[derive(Debug)]
pub struct Project {
    path: PathBuf,
    settings: ProjectSettings,
}

impl Project {
    pub fn parse(path: impl AsRef<Path>) -> Result<Self> {
        todo!();
    }
}
