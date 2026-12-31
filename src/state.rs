use serde::{Deserialize, Serialize};

use std::error::Error;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

use fs2::FileExt;
use std::fs::File;

#[derive(Debug, Serialize, Deserialize)]
pub struct App {
    pub name: String,
    pub repository_url: String,
    pub image_tag: String,
    pub container_id: String,
    pub status: String,
    pub created_at: String,
}

pub struct StateLock {
    file: File,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct AppState {
    pub apps: Vec<App>,
}

pub fn state_file_path() -> Result<PathBuf, Box<dyn Error>> {
    let home_dir = std::env::var("HOME")?;

    let state_dir = PathBuf::from(home_dir).join(".shipit");

    let state_file = state_dir.join("state.json");

    Ok(state_file)
}

pub fn load_state() -> Result<AppState, Box<dyn Error>> {
    let state_file = state_file_path()?;

    let state_dir = state_file
        .parent()
        .ok_or("Could not determine state directory")?;

    fs::create_dir_all(state_dir)?;

    if !state_file.exists() {
        let empty_state = AppState::default();

        let json = serde_json::to_string_pretty(&empty_state)?;

        fs::write(&state_file, json)?;
    }

    let contents = fs::read_to_string(&state_file)?;

    let state: AppState = serde_json::from_str(&contents)?;

    Ok(state)
}

pub fn save_state(state: &AppState) -> Result<(), Box<dyn Error>> {
    let state_file = state_file_path()?;

    let state_dir = state_file
        .parent()
        .ok_or("Could not determine state directory")?;

    fs::create_dir_all(state_dir)?;

    let json = serde_json::to_string_pretty(state)?;

    let temp_file = state_file.with_extension("json.tmp");

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&temp_file)?;

    file.write_all(json.as_bytes())?;

    file.sync_all()?;

    drop(file);

    fs::rename(&temp_file, &state_file)?;

    Ok(())
}

pub fn lock_state() -> Result<StateLock, Box<dyn Error>> {
    let state_file = state_file_path()?;

    let state_dir = state_file
        .parent()
        .ok_or("Could not determine state directory")?;

    fs::create_dir_all(state_dir)?;

    let lock_file = state_dir.join("state.lock");

    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_file)?;

    file.lock_exclusive()?;

    Ok(StateLock { file })
}

impl StateLock {
    pub fn unlock(self) -> Result<(), Box<dyn Error>> {
        self.file.unlock()?;

        Ok(())
    }
}

pub fn update_state(state: &AppState) -> Result<(), Box<dyn Error>> {
    let lock = lock_state()?;
    save_state(state)?;
    lock.unlock()?;

    Ok(())
}
