# Development Setup

## OS: Windows (guidance)

1. Install Git: https://git-scm.com/download/win
2. Install Rust: https://rustup.rs — run the installer and restart PowerShell.
3. Verify:

```powershell
rustc --version
cargo --version
```

4. Install VS Code and extensions:
- `rust-analyzer`
- `CodeLLDB`
- `crates`
- `Better TOML`
- `GitLens`

5. Clone the repo and build:

```powershell
git clone https://github.com/xcgar0/ZeroVault.git
cd ZeroVault
cargo build
```

6. Run tests:

```powershell
cargo test
```

Notes:
- On Windows, consider enabling WSL for Linux-like tooling if desired.
- Keep sensitive recovery codes offline (physical journal).
