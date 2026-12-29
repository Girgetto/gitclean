![gitclean](https://github.com/Girgetto/gitclean/assets/33903092/19280ae3-2877-4631-9a63-bfe7ce9657b5)

# gitclean

`gitclean` is an interactive terminal tool, written in Rust, that finds every `.git` folder under the current directory and lets you delete the ones you no longer need.

**[See the demo on the website](https://girgetto.github.io/gitclean/)**

## Features

- **Live results**: folders appear as they are found, and you can start working before the scan finishes.
- **You choose what goes**: nothing is deleted until you press `d` on a folder, and only its `.git` is removed. Your project files stay where they are.
- **Fast**: the scan runs in the background and skips the contents of each `.git` folder.
- **No setup**: a single binary for Linux, macOS and Windows, with nothing to configure.

## Install

### Pre-built binary

No Rust or `cargo` needed. Download the file for your platform from the [latest release](https://github.com/Girgetto/gitclean/releases/latest):

| Platform | File |
| --- | --- |
| Linux (x86_64) | `gitclean-x86_64-unknown-linux-musl.tar.gz` |
| Linux (ARM64) | `gitclean-aarch64-unknown-linux-musl.tar.gz` |
| macOS (Apple Silicon) | `gitclean-aarch64-apple-darwin.tar.gz` |
| macOS (Intel) | `gitclean-x86_64-apple-darwin.tar.gz` |
| Windows (x86_64) | `gitclean-x86_64-pc-windows-msvc.zip` |

On Linux and macOS, download it, extract it and move it to your `PATH`. For example, on an Apple Silicon Mac:

```bash
curl -L https://github.com/Girgetto/gitclean/releases/latest/download/gitclean-aarch64-apple-darwin.tar.gz | tar xz
sudo mkdir -p /usr/local/bin
sudo mv gitclean /usr/local/bin/
```

If you downloaded it with a browser on macOS and it is blocked, run `xattr -d com.apple.quarantine gitclean`.

On Windows, extract the zip and put `gitclean.exe` in a folder on your `PATH`.

### With Cargo

Requires [Rust](https://www.rust-lang.org/tools/install) 1.70 or later:

```bash
cargo install --git https://github.com/Girgetto/gitclean.git
```

## Usage

`gitclean` scans from the **current directory**, so `cd` to the folder you want to clean first:

```bash
cd ~/projects
gitclean
```

| Key | Action |
| --- | --- |
| `↑` / `↓` | Move through the list |
| `d` | Delete the selected `.git` folder |
| `q` | Quit |

> [!WARNING]
> Deleting is immediate and permanent. `gitclean` lists every `.git` folder, including ones you still use, and `d` does not ask for confirmation. Your files stay, but the repository's local history, branches and unpushed commits are gone.

## Development

```bash
git clone https://github.com/Girgetto/gitclean.git
cd gitclean
cargo run --release
```

This scans the `gitclean` checkout itself, so be careful not to delete its own `.git` folder.

### Releasing

1. Update the version in `Cargo.toml`, `Cargo.lock` and the badge in `docs/index.html`, and merge to `main`.
2. Publish a GitHub release with a new matching tag, such as `v0.1.3`. The **Release** workflow builds the binaries and attaches them.

To add binaries to an existing tag, run the **Release** workflow manually from the Actions tab.
