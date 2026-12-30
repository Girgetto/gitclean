use crate::navigator::{has_no_objects, GitDir};
use crossterm::event::KeyCode;
use std::fs;

/// How far PageUp and PageDown move.
const PAGE: usize = 10;

pub struct Repo {
    pub git_dir: GitDir,
    pub deleted: bool,
}

/// The list of repositories and what the user is doing with it.
#[derive(Default)]
pub struct App {
    pub repos: Vec<Repo>,
    pub selected: usize,
    pub scan_finished: bool,
    /// Whether the user has pressed a key, so the selection is their choice.
    touched: bool,
    /// The user has to confirm deleting the selected repository.
    pub confirming: bool,
    /// Why the last deletion failed.
    pub error: Option<String>,
    pub quit: bool,
}

impl App {
    pub fn add(&mut self, git_dirs: impl IntoIterator<Item = GitDir>) {
        self.repos.extend(git_dirs.into_iter().map(|git_dir| Repo {
            git_dir,
            deleted: false,
        }));
    }

    /// Sorts the list, which arrives in no particular order. The repository
    /// that the user selected stays selected.
    pub fn finish_scan(&mut self) {
        self.scan_finished = true;
        let selected = self.selected().map(|repo| repo.git_dir.path.clone());
        self.repos
            .sort_by(|a, b| a.git_dir.path.cmp(&b.git_dir.path));
        if let Some(path) = selected.filter(|_| self.touched) {
            self.selected = self
                .repos
                .iter()
                .position(|repo| repo.git_dir.path == path)
                .unwrap_or(0);
        }
    }

    pub fn selected(&self) -> Option<&Repo> {
        self.repos.get(self.selected)
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        self.touched = true;
        if self.confirming {
            // Other keys keep asking: a stray key must neither delete nor dismiss.
            match key {
                KeyCode::Char('y') => self.delete_selected(),
                KeyCode::Char('n') | KeyCode::Esc => self.confirming = false,
                _ => {}
            }
            return;
        }

        self.error = None;
        let last = self.repos.len().saturating_sub(1);
        match key {
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Char('d') => self.ask_to_delete(),
            KeyCode::Down | KeyCode::Char('j') => self.selected = (self.selected + 1).min(last),
            KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
            KeyCode::PageDown => self.selected = (self.selected + PAGE).min(last),
            KeyCode::PageUp => self.selected = self.selected.saturating_sub(PAGE),
            KeyCode::Home => self.selected = 0,
            KeyCode::End => self.selected = last,
            _ => {}
        }
    }

    fn ask_to_delete(&mut self) {
        if let Some(repo) = self.repos.get_mut(self.selected) {
            if !repo.deleted {
                // There may be commits since the scan, and the prompt says so.
                repo.git_dir.no_commits = has_no_objects(&repo.git_dir.path);
                self.confirming = true;
            }
        }
    }

    fn delete_selected(&mut self) {
        self.confirming = false;
        let Some(repo) = self.repos.get_mut(self.selected) else {
            return;
        };
        match fs::remove_dir_all(&repo.git_dir.path) {
            Ok(()) => repo.deleted = true,
            Err(err) => self.error = Some(format!("Could not delete it: {err}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;
    use std::path::PathBuf;

    fn app(paths: &[&PathBuf]) -> App {
        let mut app = App::default();
        app.add(paths.iter().map(|path| GitDir {
            path: path.to_path_buf(),
            no_commits: false,
        }));
        app
    }

    fn press(app: &mut App, keys: &str) {
        for key in keys.chars() {
            app.handle_key(KeyCode::Char(key));
        }
    }

    #[test]
    fn deletes_only_after_confirming() {
        let root = TestDir::new("confirm");
        let (a, b) = (root.mkdir("a/.git"), root.mkdir("b/.git"));
        fs::write(root.path().join("b/file.txt"), "keep").unwrap();
        let mut app = app(&[&a, &b]);

        app.handle_key(KeyCode::Down);
        press(&mut app, "d");
        assert!(app.confirming && b.exists());

        press(&mut app, "y");
        assert!(!app.confirming && !b.exists());
        assert!(root.path().join("b/file.txt").exists());
        assert!(a.exists());
        assert!(!app.repos[0].deleted && app.repos[1].deleted);
    }

    #[test]
    fn cancelling_and_stray_keys_do_not_delete() {
        let root = TestDir::new("cancel");
        let (a, b) = (root.mkdir("a/.git"), root.mkdir("b/.git"));
        let mut app = app(&[&a, &b]);

        press(&mut app, "dn");
        assert!(!app.confirming);

        press(&mut app, "d");
        app.handle_key(KeyCode::Esc);
        assert!(!app.confirming);

        press(&mut app, "ddqj");
        app.handle_key(KeyCode::Enter);
        app.handle_key(KeyCode::Down);
        assert!(app.confirming && !app.quit);
        assert_eq!(app.selected, 0);
        assert!(a.exists() && !app.repos[0].deleted);
    }

    #[test]
    fn y_without_a_prompt_does_nothing() {
        let root = TestDir::new("stray-y");
        let a = root.mkdir("a/.git");
        press(&mut app(&[&a]), "y");
        assert!(a.exists());
    }

    #[test]
    fn does_not_prompt_for_nothing_or_for_deleted_folders() {
        let root = TestDir::new("no-prompt");
        let mut empty = app(&[]);
        press(&mut empty, "djk");
        assert!(!empty.confirming);

        let mut app = app(&[&root.mkdir("a/.git")]);
        press(&mut app, "dyd");
        assert!(!app.confirming);
    }

    #[test]
    fn failed_deletion_is_reported_and_not_marked_deleted() {
        let root = TestDir::new("failure");
        let mut app = app(&[&root.path().join("missing/.git")]);
        press(&mut app, "dy");
        assert!(app.error.is_some());
        assert!(!app.repos[0].deleted);
    }

    #[test]
    fn navigation_stays_within_the_list() {
        let paths: Vec<_> = (0..15).map(|i| PathBuf::from(format!("{i}"))).collect();
        let mut app = app(&paths.iter().collect::<Vec<_>>());
        for (key, expected) in [
            (KeyCode::Up, 0),
            (KeyCode::PageDown, 10),
            (KeyCode::PageDown, 14),
            (KeyCode::Down, 14),
            (KeyCode::PageUp, 4),
            (KeyCode::Home, 0),
            (KeyCode::End, 14),
        ] {
            app.handle_key(key);
            assert_eq!(app.selected, expected, "{key:?}");
        }
    }

    #[test]
    fn sorting_keeps_the_selection_the_prompt_and_deleted_marks() {
        let root = TestDir::new("sorting");
        let (c, a, b) = (
            root.mkdir("c/.git"),
            root.mkdir("a/.git"),
            root.mkdir("b/.git"),
        );
        let mut app = app(&[&c, &a, &b]);
        press(&mut app, "dyjd");
        assert!(app.confirming);

        app.finish_scan();
        let order: Vec<_> = app.repos.iter().map(|r| &r.git_dir.path).collect();
        assert_eq!(order, [&a, &b, &c]);
        assert!(app.repos[2].deleted);

        press(&mut app, "y");
        assert!(!a.exists() && b.exists());
    }

    #[test]
    fn sorting_starts_at_the_top_if_no_key_was_pressed() {
        let mut app = app(&[&PathBuf::from("b"), &PathBuf::from("a")]);
        app.finish_scan();
        assert_eq!(app.selected, 0);
        assert_eq!(app.repos[0].git_dir.path, PathBuf::from("a"));
    }

    #[test]
    fn prompt_checks_for_commits_made_since_the_scan() {
        let root = TestDir::new("recheck");
        let a = root.mkdir("a/.git");
        let mut app = app(&[&a]);
        app.repos[0].git_dir.no_commits = true;
        root.mkdir("a/.git/objects/ab");
        press(&mut app, "d");
        assert!(!app.repos[0].git_dir.no_commits);
    }
}
