mod app;
mod navigator;
#[cfg(test)]
mod test_dir;

use app::App;
use crossterm::{
    event::{self, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use navigator::find_git_repos;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    prelude::{CrosstermBackend, Frame, Stylize, Terminal},
    style::{Color, Style},
    text::{Line, Text},
    widgets::{
        block::{Position, Title},
        Block, Borders, Clear, Padding, Paragraph, Row, Table, TableState, Wrap,
    },
};
use std::io::{stdout, Result};
use std::path::Path;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;

fn main() -> Result<()> {
    let path = std::env::current_dir()?;

    stdout().execute(EnterAlternateScreen)?;
    enable_raw_mode()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    terminal.clear()?;

    let git_dirs = Arc::new(Mutex::new(Vec::new()));
    let scanning_done = Arc::new(AtomicBool::new(false));

    let git_dirs_clone = Arc::clone(&git_dirs);
    let scanning_done_clone = Arc::clone(&scanning_done);

    thread::spawn(move || {
        find_git_repos(&path, &git_dirs_clone);
        scanning_done_clone.store(true, Ordering::Relaxed);
    });

    let mut table_state = TableState::default();
    let mut app = App::default();

    while !app.quit {
        let is_done = scanning_done.load(Ordering::Relaxed);
        let current_paths = git_dirs.lock().unwrap().clone();
        let num_paths = current_paths.len();

        table_state.select(Some(app.selected));

        terminal.draw(|frame| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .margin(1)
                .constraints(
                    [
                        Constraint::Percentage(10),
                        Constraint::Percentage(80),
                        Constraint::Percentage(10),
                    ]
                    .as_ref(),
                )
                .split(frame.size());

            let letters = vec![
                "_____ _ _    _____ _                  ",
                "/ ____(_) |  / ____| |                 ",
                "| |  __ _| |_| |    | | ___  __ _ _ __  ",
                "| | |_ | | __| |    | |/ _ \\/ _` | '_ \\ ",
                "| |__| | | |_| |____| |  __/ (_| | | | |",
                "\\_____|_|\\__|\\_____|_|\\___|\\__,_|_| |_|",
            ];

            frame.render_widget(
                Paragraph::new(Text::from(letters.join("\n")))
                    .block(Block::default())
                    .style(Style::default().fg(Color::White))
                    .alignment(ratatui::layout::Alignment::Center),
                chunks[0],
            );

            let status_text = if let Some(error) = &app.error {
                error.clone()
            } else if is_done {
                "q: quit | d: delete | up/down: navigate".to_string()
            } else {
                format!(
                    "Scanning... ({} found) | q: quit | d: delete | up/down: navigate",
                    num_paths
                )
            };

            let text = Text::styled(status_text, Style::default().fg(Color::White));

            let paragraph = Paragraph::new(text)
                .block(Block::default())
                .style(Style::default().fg(Color::White))
                .alignment(ratatui::layout::Alignment::Center);

            frame.render_widget(paragraph, chunks[2]);

            let rows = current_paths
                .iter()
                .enumerate()
                .map(|(i, path)| {
                    Row::new(vec![if app.deleted.contains(&i) {
                        format!("[deleted] {}", path.display())
                    } else {
                        format!("{}", path.display())
                    }])
                })
                .collect::<Vec<_>>();

            let widths = [Constraint::Percentage(100)].as_ref();

            let table = Table::new(rows, widths)
                .column_spacing(1)
                .style(Style::new().white())
                .header(
                    Row::new(vec!["Directories"])
                        .style(Style::new().bold())
                        .bottom_margin(1),
                )
                .block(Block::default().borders(Borders::ALL))
                .highlight_style(Style::new().reversed())
                .bg(Color::Black)
                .highlight_symbol(">>");

            frame.render_stateful_widget(table, chunks[1], &mut table_state);

            if let Some(path) = &app.confirming {
                draw_confirmation(frame, path);
            }
        })?;

        if event::poll(std::time::Duration::from_millis(16))? {
            if let event::Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    app.handle_key(key.code, &current_paths);
                }
            }
        }
    }

    stdout().execute(LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}

fn draw_confirmation(frame: &mut Frame, path: &Path) {
    let path = Line::from(path.display().to_string().bold());
    let path_width = path.width();
    let lines = vec![
        path,
        Line::from(""),
        Line::from("This permanently deletes the repository's local history."),
        Line::from("Your other files are not touched."),
    ];

    let screen = frame.size();
    let width = screen.width.min(70);
    // Long paths wrap, so make room for the extra lines.
    let inner_width = width.saturating_sub(4).max(1) as usize;
    let path_lines = ((path_width + inner_width - 1) / inner_width) as u16;
    let height = (path_lines + 5).min(screen.height);
    let area = Rect::new(
        (screen.width - width) / 2,
        (screen.height - height) / 2,
        width,
        height,
    );

    let block = Block::default()
        .title(" Delete this .git folder? ")
        .title(
            Title::from(" y: delete | n: cancel ")
                .position(Position::Bottom)
                .alignment(Alignment::Center),
        )
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red))
        .padding(Padding::horizontal(1));

    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .style(Style::default().fg(Color::White).bg(Color::Black))
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        area,
    );
}
