use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread;

/// A `.git` directory found by the scan.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GitDir {
    pub path: PathBuf,
    /// Nothing was ever committed or staged, as after an accidental `git init`.
    pub no_commits: bool,
}

/// Directories waiting to be read, shared by all workers.
struct Queue {
    dirs: Vec<PathBuf>,
    /// Workers that still hold directories and may add more to the queue.
    busy: usize,
}

/// Adds every `.git` directory under `start_path` to `git_dirs` as it is found.
///
/// Directories are read by several threads at once. Each worker goes depth-first
/// through its own list and only touches the shared queue when it runs out of
/// work, or when another worker has, so there is little locking.
pub fn find_git_repos(start_path: &Path, git_dirs: &Mutex<Vec<GitDir>>) {
    let queue = Mutex::new(Queue {
        dirs: vec![start_path.to_path_buf()],
        busy: 0,
    });
    let work_added = Condvar::new();
    let idle = AtomicUsize::new(0);

    thread::scope(|scope| {
        for _ in 0..worker_count() {
            scope.spawn(|| {
                while let Some(dir) = next_dir(&queue, &work_added, &idle) {
                    let mut local = vec![dir];
                    while let Some(dir) = local.pop() {
                        read_dir(&dir, &mut local, git_dirs);
                        if local.len() > 1 && idle.load(Ordering::Relaxed) > 0 {
                            let half = local.len() / 2;
                            queue.lock().unwrap().dirs.extend(local.drain(..half));
                            work_added.notify_all();
                        }
                    }
                    queue.lock().unwrap().busy -= 1;
                    // Wake the others so they can stop if this was the last work.
                    work_added.notify_all();
                }
            });
        }
    });
}

/// Scanning mostly waits for the disk, so more threads than cores helps when
/// directories are not cached yet, and costs nothing when they are.
fn worker_count() -> usize {
    let cores = thread::available_parallelism().map_or(1, |n| n.get());
    (cores * 4).min(32)
}

/// Waits for a directory to read. Returns `None` once the scan is finished.
fn next_dir(queue: &Mutex<Queue>, work_added: &Condvar, idle: &AtomicUsize) -> Option<PathBuf> {
    let mut queue = queue.lock().unwrap();
    loop {
        if let Some(dir) = queue.dirs.pop() {
            queue.busy += 1;
            return Some(dir);
        }
        if queue.busy == 0 {
            return None;
        }
        idle.fetch_add(1, Ordering::Relaxed);
        queue = work_added.wait(queue).unwrap();
        idle.fetch_sub(1, Ordering::Relaxed);
    }
}

fn read_dir(dir: &Path, subdirs: &mut Vec<PathBuf>, git_dirs: &Mutex<Vec<GitDir>>) {
    // Skip directories that can't be read, such as those without permission.
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        // `file_type` doesn't follow symlinks, so links can't cause loops.
        if !entry.file_type().map_or(false, |t| t.is_dir()) {
            continue;
        }
        if entry.file_name() == ".git" {
            // Don't descend into .git: it can contain thousands of object files.
            let path = entry.path();
            let no_commits = has_no_objects(&path);
            git_dirs.lock().unwrap().push(GitDir { path, no_commits });
        } else {
            subdirs.push(entry.path());
        }
    }
}

/// Whether the repository stores no objects at all, so it can't have commits.
/// When in doubt the answer is `false`, so that history is never overlooked.
pub fn has_no_objects(git_dir: &Path) -> bool {
    let objects = git_dir.join("objects");
    let Ok(entries) = fs::read_dir(&objects) else {
        return false;
    };
    // `git init` creates only these two. Commits add others, or fill `pack`.
    for entry in entries {
        match entry {
            Ok(entry) if entry.file_name() == "info" || entry.file_name() == "pack" => {}
            _ => return false,
        }
    }
    let pack_is_empty = match fs::read_dir(objects.join("pack")) {
        Ok(mut packs) => packs.next().is_none(),
        Err(err) => err.kind() == ErrorKind::NotFound,
    };
    // `info/alternates` points to objects stored in another repository.
    pack_is_empty && !objects.join("info/alternates").exists()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;

    fn scan(root: &Path) -> Vec<PathBuf> {
        let found = Mutex::new(Vec::new());
        find_git_repos(root, &found);
        let mut found: Vec<GitDir> = found.into_inner().unwrap();
        found.sort();
        found.into_iter().map(|git_dir| git_dir.path).collect()
    }

    #[test]
    fn finds_every_git_dir_including_nested_and_hidden() {
        let root = TestDir::new("finds");
        let mut expected = vec![
            root.mkdir(".git"),
            root.mkdir("a/.git"),
            root.mkdir("a/b/c/.git"),
            root.mkdir(".hidden/.git"),
        ];
        for i in 0..200 {
            expected.push(root.mkdir(&format!("many/p{i}/deep/er/.git")));
        }
        expected.sort();
        assert_eq!(scan(root.path()), expected);
    }

    #[test]
    fn ignores_git_files_lookalikes_and_git_contents() {
        let root = TestDir::new("ignores");
        let repo = root.mkdir("repo/.git");
        root.mkdir("repo/.git/modules/sub/.git");
        root.mkdir("repo/.github");
        root.mkdir("bare.git");
        root.mkdir("worktree");
        fs::write(root.path().join("worktree/.git"), "gitdir: elsewhere").unwrap();
        assert_eq!(scan(root.path()), vec![repo]);
    }

    #[cfg(unix)]
    #[test]
    fn does_not_follow_symlinks() {
        let root = TestDir::new("symlinks");
        let repo = root.mkdir("repo/.git");
        std::os::unix::fs::symlink(root.path(), root.path().join("loop")).unwrap();
        assert_eq!(scan(root.path()), vec![repo]);
    }

    #[test]
    fn handles_empty_and_missing_directories() {
        let root = TestDir::new("empty");
        assert!(scan(root.path()).is_empty());
        assert!(scan(&root.path().join("missing")).is_empty());
    }

    #[test]
    fn recognises_repositories_without_commits() {
        let root = TestDir::new("no-commits");
        let init = |name: &str| {
            let git = root.mkdir(&format!("{name}/.git"));
            root.mkdir(&format!("{name}/.git/objects/info"));
            root.mkdir(&format!("{name}/.git/objects/pack"));
            git
        };
        assert!(has_no_objects(&init("new")));

        let loose = init("loose");
        root.mkdir("loose/.git/objects/ab");
        assert!(!has_no_objects(&loose));

        let packed = init("packed");
        fs::write(packed.join("objects/pack/pack-1.pack"), "").unwrap();
        assert!(!has_no_objects(&packed));

        let shared = init("shared");
        fs::write(shared.join("objects/info/alternates"), "/elsewhere").unwrap();
        assert!(!has_no_objects(&shared));

        assert!(!has_no_objects(&root.mkdir("broken/.git")));
    }
}
