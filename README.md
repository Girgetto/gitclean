![gitclean](https://github.com/Girgetto/gitclean/assets/33903092/19280ae3-2877-4631-9a63-bfe7ce9657b5)

# gitclean

`gitclean` is an interactive terminal tool, written in Rust, that finds every `.git` folder under the current directory and lets you delete the ones you no longer need.

**[See the demo on the website](https://girgetto.github.io/gitclean/)**

## Why

It's easy to run `git init` in the wrong folder, such as your home directory, `Documents` or the parent of all your projects. Because `.git` is hidden, you may never notice that the folder has become a repository.

`gitclean` makes those hidden `.git` folders visible, so you can spot the ones that shouldn't be there and delete them.

## Features

- **Live results**: folders appear as they are found, and you can start working before the scan finishes.
- **You choose what goes**: nothing is deleted until you press `d` on a folder and confirm with `y`, and only its `.git` is removed. Your project files stay where they are.
- **Spots accidents**: repositories without a single commit, as left by a stray `git init`, are marked `no commits`.
- **Fast**: the scan reads many folders in parallel and skips the contents of each `.git` folder.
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
| `↑` / `↓` or `k` / `j` | Move through the list |
| `PgUp` / `PgDn` | Move 10 rows |
| `Home` / `End` | Go to the first or last row |
| `d` | Delete the selected `.git` folder (asks first) |
| `y` / `n` | Confirm or cancel the deletion |
| `q` or `Ctrl+C` | Quit |

> [!WARNING]
> Deleting is permanent. `gitclean` lists every `.git` folder, including ones you still use, so check the path before you confirm. Your files stay, but the repository's local history, branches and unpushed commits are gone.

## Development

```bash
git clone https://github.com/Girgetto/gitclean.git
cd gitclean
cargo run --release
```

Run the tests with `cargo test`.

`cargo run` scans the `gitclean` checkout itself, so be careful not to delete its own `.git` folder.

### Releasing

1. Update the version in `Cargo.toml`, `Cargo.lock` and the badge in `docs/index.html`, and merge to `main`.
2. Publish a GitHub release with a new matching tag, such as `v0.1.5`. The **Release** workflow attaches each binary as soon as it is built.

If a build fails, for example because GitHub has no free macOS runners, open the run in the Actions tab and choose **Re-run failed jobs**. The other binaries stay on the release.

To add binaries to an existing tag, run the **Release** workflow manually from the Actions tab.
