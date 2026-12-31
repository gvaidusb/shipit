use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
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

pub async fn ensure_caddy() -> Result<(), Box<dyn Error>> {
    ensure_network().await?;

    let home_dir = std::env::var("HOME")?;
    let shipit_dir = PathBuf::from(home_dir).join(".shipit");
    fs::create_dir_all(&shipit_dir)?;

    let caddyfile = shipit_dir.join("Caddyfile");

    if !caddyfile.exists() {
        fs::write(&caddyfile, "")?;
    }

    let inspect = Command::new("docker")
        .args(["inspect", "shipit-caddy"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await?;

    if inspect.success() {
        let status = Command::new("docker")
            .args(["start", "shipit-caddy"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await?;

        if !status.success() {
            return Err("Failed to start existing Caddy container".into());
        }

        return Ok(());
    }

    let output = Command::new("docker")
        .arg("run")
        .arg("-d")
        .arg("--name")
        .arg("shipit-caddy")
        .arg("--restart")
        .arg("unless-stopped")
        .arg("--network")
        .arg("shipit-network")
        .arg("-p")
        .arg("80:80")
        .arg("-p")
        .arg("443:443")
        .arg("-p")
        .arg("443:443/udp")
        .arg("-v")
        .arg(format!("{}:/etc/caddy/Caddyfile:ro", caddyfile.display()))
        .arg("-v")
        .arg("shipit-caddy-data:/data")
        .arg("-v")
        .arg("shipit-caddy-config:/config")
        .arg("caddy:2")
        .output()
        .await?;

    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Failed to start Caddy: {}", error).into());
    }

    println!("Caddy started successfully!");

    Ok(())
}

pub async fn configure_route(name: &str) -> Result<(), Box<dyn Error>> {
    let home_dir = std::env::var("HOME")?;

    let caddyfile = PathBuf::from(home_dir).join(".shipit").join("Caddyfile");

    let existing_config = fs::read_to_string(&caddyfile)?;

    let domain = format!("{}.localhost", name);

    let route = format!(
        "{} {{\n    reverse_proxy shipit-{}:3000\n}}\n",
        domain, name
    );

    let lines: Vec<&str> = existing_config.lines().collect();
    let mut updated_lines = Vec::new();
    let mut skipping = false;

    let mut depth = 0;

    for line in lines {
        if !skipping && line.trim() == format!("{} {{", domain) {
            skipping = true;
            depth = 1;
            continue;
        }

        if skipping {
            depth += line.matches('{').count() as i32;
            depth -= line.matches('}').count() as i32;
            if depth == 0 {
                skipping = false;
            }
            continue;
        }

        updated_lines.push(line);
    }

    let mut config = updated_lines.join("\n");

    if !config.is_empty() {
        config.push('\n');
    }

    config.push_str(&route);

    fs::write(&caddyfile, config)?;

    let output = Command::new("docker")
        .args([
            "exec",
            "shipit-caddy",
            "caddy",
            "reload",
            "--config",
            "/etc/caddy/Caddyfile",
        ])
        .output()
        .await?;

    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);

        return Err(format!("Caddy reload failed: {}", error).into());
    }

    println!("Caddy route configured for {}", domain);

    Ok(())
}

pub async fn show_logs(name: &str) -> Result<(), Box<dyn Error>> {
    let container_name = format!("shipit-{}", name);

    let status = Command::new("docker")
        .arg("logs")
        .arg(&container_name)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .await?;

    if !status.success() {
        return Err(format!("Failed to retrieve logs for {}", name).into());
    }

    Ok(())
}

pub async fn stop_container(name: &str) -> Result<(), Box<dyn Error>> {
    let container_name = format!("shipit-{}", name);

    let status = Command::new("docker")
        .arg("stop")
        .arg(&container_name)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .await?;

    if !status.success() {
        return Err(format!("Container '{}' could not be stopped", name).into());
    }

    Ok(())
}
