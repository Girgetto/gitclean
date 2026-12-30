mod app;
mod navigator;
#[cfg(test)]
mod test_dir;
mod ui;

use app::App;
use crossterm::{
    cursor::Show,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use navigator::find_git_repos;
use ratatui::{
    prelude::{CrosstermBackend, Terminal},
    widgets::TableState,
};
use std::io::{stdout, Result};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::Duration;

/// Gives the terminal back in a usable state, also after an error or a panic.
struct RestoreTerminal;

impl Drop for RestoreTerminal {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = stdout().execute(LeaveAlternateScreen);
        let _ = stdout().execute(Show);
    }
}

fn main() -> Result<()> {
    let root = std::env::current_dir()?;

    let _restore = RestoreTerminal;
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    terminal.clear()?;

    let found = Arc::new(Mutex::new(Vec::new()));
    let scan_finished = Arc::new(AtomicBool::new(false));
    thread::spawn({
        let (root, found, scan_finished) = (root.clone(), found.clone(), scan_finished.clone());
        move || {
            find_git_repos(&root, &found);
            scan_finished.store(true, Ordering::Release);
        }
    });

    let mut app = App::default();
    let mut table = TableState::default();
    let mut tick = 0;

    while !app.quit {
        // Check this first: once it is set, `found` has everything.
        let finished = scan_finished.load(Ordering::Acquire);
        app.add(found.lock().unwrap().drain(..));
        if finished && !app.scan_finished {
            app.finish_scan();
        }

        terminal.draw(|frame| ui::draw(frame, &app, &mut table, &root, tick / 2))?;
        tick += 1;

        // Keys are handled right away. The timeout only sets how often new
        // results are shown, and there are none after the scan.
        let timeout = Duration::from_millis(if app.scan_finished { 1000 } else { 50 });
        if event::poll(timeout)? {
            match event::read()? {
                // In raw mode, Ctrl+C arrives as an ordinary key.
                Event::Key(key)
                    if key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL) =>
                {
                    app.quit = true;
                }
                // Don't act on a list or prompt that can't be seen.
                Event::Key(key)
                    if key.kind == KeyEventKind::Press
                        && (key.code == KeyCode::Char('q') || ui::fits(terminal.size()?)) =>
                {
                    app.handle_key(key.code)
                }
                _ => {}
            }
        }
    }
    Ok(())
}
