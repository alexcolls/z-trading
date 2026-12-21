# Prerequisites

## Required Tools

You need the following tools installed on your system:

### Rust Toolchain
- **rustup** (Rust toolchain installer)
- **cargo** (Rust package manager)
- **rustc** (Rust compiler - stable channel)

### Node.js & Package Manager
- **Node.js** 22.22+ or 24.15+
- **Yarn** (via corepack)

### Docker
- **Docker** 
- **Docker Compose** (Docker CLI with `docker compose` command)

### Version Control
- **Git**

## Verification & Installation

### Check Rust
```bash
rustup --version
rustc --version
cargo --version
```

If not installed:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Check Node.js & Yarn
```bash
node -v
corepack enable
yarn -v
```

### Check Docker
```bash
docker --version
docker compose version
```

### Check Git
```bash
git --version
```

## Optional Tools

### SQLx CLI (for database migrations)
```bash
cargo install sqlx-cli --no-default-features --features postgres,rustls
```

This tool is useful for managing PostgreSQL migrations but not strictly required for development.

## Next Steps

From the `src/nexow` folder:

1. Copy `.env.sample` to `.env` and set your own passwords
2. Run `cargo run -p nexow -- check` to verify your setup
3. Follow the [quick start](../README.md#quick-start) to build and launch the platform
