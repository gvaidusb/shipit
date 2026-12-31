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

pub async fn ensure_network() -> Result<(), Box<dyn Error>> {
    let inspect_status = Command::new("docker")
        .args(["network", "inspect", "shipit-network"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await?;

    if inspect_status.success() {
        return Ok(());
    }

    let output = Command::new("docker")
        .args(["network", "create", "shipit-network"])
        .output()
        .await?;

    if !output.status.success() {
        let error_message = String::from_utf8_lossy(&output.stderr);

        return Err(format!("Failed to create Docker network: {error_message}").into());
    }

    Ok(())
}

pub async fn run_container(name: &str, image_tag: &str) -> Result<String, Box<dyn Error>> {
    ensure_network().await?;

    let container_name = format!("shipit-{}", name);

    let output = Command::new("docker")
        .arg("run")
        .arg("-d")
        .arg("--name")
        .arg(&container_name)
        .arg("--memory=512m")
        .arg("--cpus=1")
        .arg("--restart")
        .arg("unless-stopped")
        .arg("-e")
        .arg("PORT=3000")
        .arg("--network")
        .arg("shipit-network")
        .arg(image_tag)
        .output()
        .await?;

    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Docker container failed to start: {}", error).into());
    }

    let container_id = String::from_utf8(output.stdout)?;

    Ok(container_id.trim().to_string())
}
