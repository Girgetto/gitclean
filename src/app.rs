use crossterm::event::KeyCode;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// What the user has selected and done. Folders are referred to by their index
/// in the scan results, which only ever grow.
#[derive(Default)]
pub struct App {
    pub selected: usize,
    pub deleted: HashSet<usize>,
    /// The folder waiting for the user to confirm its deletion.
    pub confirming: Option<PathBuf>,
    /// Why the last deletion failed.
    pub error: Option<String>,
    pub quit: bool,
}

impl App {
    pub fn handle_key(&mut self, key: KeyCode, paths: &[PathBuf]) {
        if let Some(path) = self.confirming.take() {
            match key {
                KeyCode::Char('y') => self.delete(&path),
                KeyCode::Char('n') | KeyCode::Esc => {}
                // Keep asking: a stray key must neither delete nor dismiss.
                _ => self.confirming = Some(path),
            }
            return;
        }

        self.error = None;
        match key {
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Char('d') if !self.deleted.contains(&self.selected) => {
                self.confirming = paths.get(self.selected).cloned();
            }
            KeyCode::Down if self.selected + 1 < paths.len() => self.selected += 1,
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            _ => {}
        }
    }

    fn delete(&mut self, path: &Path) {
        match fs::remove_dir_all(path) {
            Ok(()) => {
                self.deleted.insert(self.selected);
            }
            Err(err) => self.error = Some(format!("Could not delete {}: {err}", path.display())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;

    fn press(app: &mut App, keys: &str, paths: &[PathBuf]) {
        for key in keys.chars() {
            app.handle_key(KeyCode::Char(key), paths);
        }
    }

    #[test]
    fn deletes_only_after_confirming() {
        let root = TestDir::new("confirm");
        let paths = [root.mkdir("a/.git"), root.mkdir("b/.git")];
        fs::write(root.path().join("b/file.txt"), "keep").unwrap();
        let mut app = App::default();

        app.handle_key(KeyCode::Down, &paths);
        press(&mut app, "d", &paths);
        assert_eq!(app.confirming.as_ref(), Some(&paths[1]));
        assert!(paths[1].exists());

        press(&mut app, "y", &paths);
        assert!(app.confirming.is_none());
        assert!(!paths[1].exists());
        assert!(root.path().join("b/file.txt").exists());
        assert!(paths[0].exists());
        assert_eq!(app.deleted, HashSet::from([1]));
    }

    #[test]
    fn cancelling_and_stray_keys_do_not_delete() {
        let root = TestDir::new("cancel");
        let paths = [root.mkdir("a/.git"), root.mkdir("b/.git")];
        let mut app = App::default();

        press(&mut app, "dn", &paths);
        assert!(app.confirming.is_none());

        press(&mut app, "d", &paths);
        app.handle_key(KeyCode::Esc, &paths);
        assert!(app.confirming.is_none());

        press(&mut app, "ddq", &paths);
        app.handle_key(KeyCode::Enter, &paths);
        app.handle_key(KeyCode::Down, &paths);
        assert_eq!(app.confirming.as_ref(), Some(&paths[0]));
        assert_eq!(app.selected, 0);
        assert!(!app.quit);
        assert!(paths[0].exists() && app.deleted.is_empty());
    }

    #[test]
    fn y_without_a_prompt_does_nothing() {
        let root = TestDir::new("stray-y");
        let paths = [root.mkdir("a/.git")];
        let mut app = App::default();
        press(&mut app, "y", &paths);
        assert!(paths[0].exists());
    }

    #[test]
    fn does_not_prompt_for_nothing_or_for_deleted_folders() {
        let root = TestDir::new("no-prompt");
        let mut app = App::default();
        press(&mut app, "d", &[]);
        assert!(app.confirming.is_none());

        let paths = [root.mkdir("a/.git")];
        press(&mut app, "dyd", &paths);
        assert!(app.confirming.is_none());
    }

    #[test]
    fn failed_deletion_is_reported_and_not_marked_deleted() {
        let root = TestDir::new("failure");
        let paths = [root.path().join("missing/.git")];
        let mut app = App::default();
        press(&mut app, "dy", &paths);
        assert!(app.error.is_some());
        assert!(app.deleted.is_empty());
    }
}
