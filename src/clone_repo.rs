use std::error::Error;
use std::process::Command;
use tempfile::TempDir;

pub fn clone_repository(url: &str) -> Result<TempDir, Box<dyn Error>> {
    let temp_dir = tempfile::tempdir()?;

    let repo_path = temp_dir.path().join("repo");

    let status = Command::new("git")
        .arg("clone")
        .arg("--depth")
        .arg("1")
        .arg(url)
        .arg(&repo_path)
        .status()?;

    if !status.success() {
        return Err("Git clone failed".into());
    }

    Ok(temp_dir)
}
