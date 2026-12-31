# shipit

**Deploy your GitHub repositories to your own server with a single command.**

shipit is a self-hosted deployment tool written in Rust. It takes a public GitHub repository, builds its Dockerfile, and makes the application accessible through a public URL.

The goal is simple: deploy applications without depending on a third-party deployment platform, while keeping control over your infrastructure.

> **Status: Early development**
>
> The CLI foundation, input validation, Git cloning, Docker image building, and initial container management are implemented. Persistent state, application health checks, routing, release management, and webhook functionality are still under development.

---

## Overview

With shipit, the intended workflow is:

```bash
shipit deploy https://github.com/owner/repo
```

Enter an application name, and shipit will:

1. Clone the GitHub repository.
2. Build its Dockerfile.
3. Start a new application container.
4. Verify that the application is healthy.
5. Route public traffic to the application.
6. Print its deployment URL.

For subsequent updates:

```bash
shipit redeploy my-app
```

A failed deployment should never take down the previously working release.

---

## Features

### Deployment
- Deploy public GitHub repositories.
- Build applications directly from their Dockerfiles.
- Stream build output in the terminal.
- Automatically assign public application URLs.

### Release management
- Zero-downtime redeployments.
- Health checks before switching traffic.
- Automatic preservation of the previous working release.
- Rollback to previous releases.
- Keep the last three release images.

### Infrastructure
- Rust-based CLI application.
- Docker-powered application isolation.
- Caddy reverse proxy for application routing.
- Automatic HTTPS through Caddy.
- JSON-based persistent deployment state.
- Dedicated Docker network for application containers.

### GitHub integration
- Deploy automatically when code is pushed to the default branch.
- Verify webhook signatures using HMAC SHA-256.
- Ignore unsigned or invalid webhook requests.

---

## Architecture

shipit is designed as a CLI-based deployment manager. It manages Docker containers, persistent state, and reverse-proxy configuration on the deployment server.

The CLI does not need a permanently running HTTP server. A small Axum HTTP server will be started separately through the `serve` command when GitHub webhook integration is enabled.

```mermaid
flowchart TD
    A[Developer] --> B[shipit CLI]
    B --> C[Deployment Manager]

    C --> D[GitHub Repository]
    C --> E[Docker Engine]
    C --> F[JSON State]

    E --> G[Application Containers]
    H[Public Traffic] --> I[Caddy Reverse Proxy]
    I --> G

    J[GitHub Webhook] --> K[Axum Webhook Server]
    K --> C
```

### Technology stack

| Technology | Responsibility |
|---|---|
| Rust | Core application |
| Clap | CLI argument parsing |
| Tokio | Asynchronous runtime |
| Axum | Webhook HTTP server |
| Docker | Building and running applications |
| Caddy | Reverse proxy and HTTPS |
| Git | Cloning repositories |
| JSON | Persistent application state |

---

## Installation

**Prerequisites**

- Linux or WSL2
- Rust and Cargo
- Git
- Docker Engine or Docker Desktop with WSL2 integration

### Build from source

Clone the repository:

```bash
git clone https://github.com/gvaidusb/shipit.git
cd shipit
```

Build the project:

```bash
cargo build --release
```

Run the CLI:

```bash
cargo run -- --help
```

> Build and installation instructions will be updated as the project becomes functional.

---

## Commands

The planned command interface:

| Command | Description |
|---|---|
| `shipit deploy <url>` | Deploy a GitHub repository |
| `shipit redeploy <name>` | Deploy the latest repository code |
| `shipit rollback <name>` | Restore the previous release |
| `shipit list` | List deployed applications |
| `shipit logs <name>` | View application logs |
| `shipit stop <name>` | Stop and remove an application |
| `shipit webhook <name>` | Display webhook URL and secret |
| `shipit serve` | Start the webhook HTTP server |

---

## Deployment lifecycle

Every release follows the same process:

1. Clone the repository into a temporary directory.
2. Build a new Docker image.
3. Start a new container without exposing its port publicly.
4. Perform a health check through the Caddy container.
5. Update the Caddy configuration.
6. Reload Caddy.
7. Drain and remove the previous container.

If any step fails before traffic switches, the new release is discarded and the existing release remains available.

---

## Application requirements

Applications deployed through shipit must:

- Include a `Dockerfile` in the repository root.
- Listen on `0.0.0.0`.
- Listen on the port specified by `PORT`, which shipit sets to `3000`.
- Return a successful response to `GET /`.
- Not require a separate database.

### Resource limits

Application containers will have:

| Resource | Limit |
|---|---|
| Memory | 512 MB |
| CPU | 1 CPU |
| Published ports | None |
| Privileged mode | Disabled |
| Restart policy | Unless stopped |

---

## Domain configuration

shipit supports three deployment environments:

| Environment | Example |
|---|---|
| Local development | `http://my-app.localhost` |
| VPS without a custom domain | `http://my-app.SERVER_IP.sslip.io` |
| Custom domain | `https://my-app.example.com` |

Configure the deployment domain using:

```bash
export SHIPIT_DOMAIN="example.com"
export SHIPIT_HTTPS="true"
```

---

## Security

Security is a core design requirement.

- Only public GitHub repositories are supported.
- Only repositories owned or authorized by the operator should be deployed.
- Application containers never run in privileged mode.
- Containers do not publish application ports directly.
- Container CPU and memory usage are restricted.
- GitHub webhook requests must pass HMAC SHA-256 verification.
- Only ports 22, 80 and 443 should be exposed through the VPS firewall.
- Deployment state is stored locally and written atomically.
- Deployment operations must not modify state concurrently.

**Important:** Building a Dockerfile executes repository-controlled code. Only deploy repositories you trust.

---

## Development roadmap

shipit is being developed incrementally.

### CLI and container foundation
- [x] Rust project setup
- [x] CLI command definitions
- [x] Application name validation
- [x] GitHub repository URL validation
- [x] Interactive deployment input
- [x] Git repository cloning
- [x] Docker image building
- [x] Container startup
- [x] Container resource limits
- [x] Dedicated Docker network
- [x] No published application ports

### Deployment management
- [ ] Persistent JSON state
- [ ] Atomic state updates and file locking
- [ ] Caddy container management
- [ ] Caddy configuration generation
- [ ] Caddy routing and reload
- [ ] Application health checks
- [ ] Application listing and logs
- [ ] Stop and cleanup

### Release management
- [ ] Zero-downtime redeployment
- [ ] Release rollback
- [ ] Keep the last three release images
- [ ] Serialize deployment operations

### Production infrastructure
- [ ] Ubuntu VPS deployment
- [ ] Domain configuration
- [ ] Automatic HTTPS configuration
- [ ] Firewall configuration

### GitHub integration
- [ ] Webhook configuration
- [ ] Axum webhook HTTP server
- [ ] HMAC SHA-256 signature verification
- [ ] Automatic deployment on default-branch pushes

### Testing and documentation
- [ ] Node.js example application
- [ ] Python example application
- [ ] Automated tests and CI
- [ ] Documentation and deployment demo

---

## Project structure

The project is being developed in Rust with a modular architecture.

Current structure:

```text
shipit/
├── Cargo.toml
├── Cargo.lock
├── README.md
└── src/
    ├── main.rs
    ├── validation.rs
    ├── clone_repo.rs
    └── docker.rs
```

Additional modules will be introduced as state management, routing, release management, and webhook functionality are implemented.

---

## Why shipit?

Most deployment platforms abstract away the infrastructure. shipit takes a different approach.

The objective is to build a small deployment system where the operator controls the server, Docker containers, networking, routing, and application releases.

This project is also an exploration of systems programming with Rust, process management, container orchestration, networking, and reliable deployment workflows.

---

**Built with Rust. Deployed with Docker. Controlled by you.**