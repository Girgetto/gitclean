![gitclean](https://github.com/Girgetto/gitclean/assets/33903092/19280ae3-2877-4631-9a63-bfe7ce9657b5)

# gitclean

`gitclean` is a command-line utility written in Rust, designed to help developers and system administrators clean up unused `.git` directories. It provides an interactive interface to navigate through directories starting from where you initialize the `gitclean` command. You can then choose which `.git` folders to delete using the arrow keys and the 'd' key.

## Features

- **Interactive Navigation**: Easily navigate through your file system starting from the current directory.
- **Safe Deletion**: Preview and select `.git` directories before deciding to delete them.
- **Efficient Clean-up**: Quickly free up space and declutter your development environment.

## Requirements

- To build from source: [Rust](https://www.rust-lang.org/tools/install) 1.70 or later (includes `cargo`)
- The [pre-built binaries](#download-the-pre-built-binary) have no requirements

## Usage

### Run from source

Clone the repository and run directly with Cargo:

```bash
git clone https://github.com/Girgetto/gitclean.git
cd gitclean
cargo run --release
```

`gitclean` starts in the **current working directory**, so `cd` to the root you want to scan before running it.

### Install globally

Install the binary into `~/.cargo/bin` so it is available anywhere on your `PATH`:

```bash
cargo install --path .
```

Then launch it from any directory:

```bash
cd ~/projects
gitclean
```

### Download the pre-built binary

No Rust or `cargo` needed. Download the file for your platform from the [latest release](https://github.com/Girgetto/gitclean/releases/latest):

| Platform | File |
| --- | --- |
| Linux (x86_64) | `gitclean-x86_64-unknown-linux-musl.tar.gz` |
| Linux (ARM64) | `gitclean-aarch64-unknown-linux-musl.tar.gz` |
| macOS (Apple Silicon) | `gitclean-aarch64-apple-darwin.tar.gz` |
| macOS (Intel) | `gitclean-x86_64-apple-darwin.tar.gz` |
| Windows (x86_64) | `gitclean-x86_64-pc-windows-msvc.zip` |

On Linux and macOS, extract it and move it to your `PATH`, for example:

```bash
curl -L https://github.com/Girgetto/gitclean/releases/latest/download/gitclean-aarch64-apple-darwin.tar.gz | tar xz
sudo mkdir -p /usr/local/bin
sudo mv gitclean /usr/local/bin/
```

If you downloaded it with a browser on macOS and it is blocked, run `xattr -d com.apple.quarantine gitclean`.

On Windows, extract the zip and put `gitclean.exe` in a folder on your `PATH`.

## Releasing

Pushing a `v*` tag, or publishing a release with a new tag on GitHub, builds the binaries and attaches them to that release. To add binaries to an existing tag, run the **Release** workflow manually from the Actions tab.
