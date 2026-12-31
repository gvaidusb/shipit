use std::error::Error;
use std::path::Path;
use std::process::Stdio;

use tokio::process::Command;
use tokio::time::{Duration, timeout};

pub async fn build_image(repo_path: &Path, image_tag: &str) -> Result<(), Box<dyn Error>> {
    let mut child = Command::new("docker")
        .arg("build")
        .arg("--progress=plain")
        .arg("-t")
        .arg(image_tag)
        .arg(repo_path)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()?;

    println!("Docker build started...");

    let result = timeout(Duration::from_secs(600), child.wait()).await;

    match result {
        Ok(Ok(status)) => {
            if status.success() {
                println!("Docker image built successfully!");
                Ok(())
            } else {
                Err("Docker image build failed".into())
            }
        }

        Ok(Err(error)) => Err(Box::new(error)),

        Err(_) => {
            let _ = child.kill().await;
            Err("Docker build exceeded the 10-minute timeout".into())
        }
    }
}
