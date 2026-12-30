use crate::app::{App, Repo};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{
        block::{Position, Title},
        Block, BorderType, Borders, Clear, Padding, Paragraph, Row, Table, TableState, Wrap,
    },
};
use std::path::Path;

const LOGO: [&str; 6] = [
    r"  _____ _ _    _____ _                  ",
    r" / ____(_) |  / ____| |                 ",
    r"| |  __ _| |_| |    | | ___  __ _ _ __  ",
    r"| | |_ | | __| |    | |/ _ \/ _` | '_ \ ",
    r"| |__| | | |_| |____| |  __/ (_| | | | |",
    r" \_____|_|\__|\_____|_|\___|\__,_|_| |_|",
];
const NO_COMMITS: &str = "no commits";
const SPINNER: [&str; 4] = ["|", "/", "-", "\\"];

// The terminal's own text and background colors are kept, so that gitclean is
// readable on light themes too.
const ACCENT: Color = Color::Cyan;

/// `root` is the scanned directory and `tick` advances the spinner.
pub fn draw(frame: &mut Frame, app: &App, table: &mut TableState, root: &Path, tick: usize) {
    let screen = frame.size();
    // Too small to show what would be deleted.
    if !fits(screen) {
        frame.render_widget(Paragraph::new("Window too small"), screen);
        return;
    }
    // The logo is only worth its space on a tall terminal.
    let show_logo = screen.height >= 26 && screen.width as usize >= LOGO[0].len();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(if show_logo { LOGO.len() as u16 + 1 } else { 0 }),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(screen);

    if show_logo {
        let logo: Vec<Line> = LOGO.iter().map(|line| Line::from(*line)).collect();
        frame.render_widget(
            Paragraph::new(logo).fg(ACCENT).alignment(Alignment::Center),
            chunks[0],
        );
    }
    draw_list(frame, app, table, root, tick, chunks[1]);
    draw_footer(frame, app, chunks[2]);
    if app.confirming {
        if let Some(repo) = app.selected() {
            draw_confirmation(frame, repo);
        }
    }
}

/// Whether there is room for the list and the prompt.
pub fn fits(screen: Rect) -> bool {
    screen.width >= 40 && screen.height >= 10
}

fn draw_list(
    frame: &mut Frame,
    app: &App,
    table: &mut TableState,
    root: &Path,
    tick: usize,
    area: Rect,
) {
    let count = app.repos.len();
    let status = if app.scan_finished {
        format!(" {count} found ")
    } else {
        format!(
            " {} Scanning... {count} found ",
            SPINNER[tick % SPINNER.len()]
        )
    };
    let title_width = area.width.saturating_sub(6) as usize;
    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(Span::styled(
            format!(" {} ", keep_end(&root.display().to_string(), title_width)),
            Style::default().fg(ACCENT).bold(),
        ))
        .title(Title::from(status.fg(ACCENT)).position(Position::Bottom));
    if count > 0 {
        block = block.title(
            Title::from(format!(" {} of {count} ", app.selected + 1).fg(ACCENT))
                .position(Position::Bottom)
                .alignment(Alignment::Right),
        );
    }

    if count == 0 {
        let message = if app.scan_finished {
            "No .git folders here. Nothing to clean!"
        } else {
            "Looking for .git folders..."
        };
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let middle = Rect {
            y: inner.y + inner.height / 2,
            height: inner.height.min(1),
            ..inner
        };
        frame.render_widget(Paragraph::new(message).alignment(Alignment::Center), middle);
        return;
    }

    let marker = "> ";
    let label_width = NO_COMMITS.len() as u16;
    // Borders, the marker, the gap between the columns and a right margin.
    let path_width = area.width.saturating_sub(2 + 2 + 2 + label_width + 1);
    let rows = app.repos.iter().map(|repo| {
        let path = keep_end(&relative(&repo.git_dir.path, root), path_width as usize);
        if repo.deleted {
            Row::new([
                Span::from(path).add_modifier(Modifier::CROSSED_OUT),
                Span::from("deleted"),
            ])
            .fg(Color::DarkGray)
        } else if repo.git_dir.no_commits {
            Row::new([Span::from(path), Span::from(NO_COMMITS).fg(Color::Yellow)])
        } else {
            Row::new([path, String::new()])
        }
    });
    let widths = [
        Constraint::Length(path_width),
        Constraint::Length(label_width),
    ];
    table.select(Some(app.selected));
    frame.render_stateful_widget(
        Table::new(rows, widths)
            .column_spacing(2)
            .block(block)
            .highlight_symbol(marker)
            .highlight_style(Style::default().reversed()),
        area,
        table,
    );
}

fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    let line = if let Some(error) = &app.error {
        Line::from(error.as_str().fg(Color::Red).bold())
    } else if app.confirming {
        // The prompt shows its own keys.
        Line::default()
    } else {
        keys(&[("up/down", "move"), ("d", "delete"), ("q", "quit")])
    };
    frame.render_widget(Paragraph::new(line).alignment(Alignment::Center), area);
}

fn keys(keys: &[(&'static str, &'static str)]) -> Line<'static> {
    let mut spans = Vec::new();
    for (i, (key, action)) in keys.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw("   "));
        }
        spans.push(key.fg(ACCENT).bold());
        spans.push(Span::raw(format!(" {action}")));
    }
    Line::from(spans)
}

fn draw_confirmation(frame: &mut Frame, repo: &Repo) {
    let path = Line::from(repo.git_dir.path.display().to_string().bold());
    let path_width = path.width();
    let history = if repo.git_dir.no_commits {
        "This repository has no commits, so no history is lost."
    } else {
        "This permanently deletes the repository's local history."
    };
    let lines = vec![
        path,
        Line::from(""),
        Line::from(history),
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
        .title(" Delete this .git folder? ".bold())
        .title(
            Title::from(" y: delete | n: cancel ".bold())
                .position(Position::Bottom)
                .alignment(Alignment::Center),
        )
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Red))
        .padding(Padding::horizontal(1));

    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn relative(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// Shortens text from the start, because the end of a path identifies it.
fn keep_end(text: &str, width: usize) -> String {
    if Span::raw(text).width() <= width {
        return text.to_string();
    }
    let end = text
        .char_indices()
        .map(|(i, _)| &text[i..])
        .find(|end| Span::raw(*end).width() < width)
        .unwrap_or("");
    format!("…{end}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::navigator::GitDir;
    use ratatui::{backend::TestBackend, Terminal};

    fn app(paths: &[(&str, bool)]) -> App {
        let mut app = App::default();
        app.add(paths.iter().map(|(path, no_commits)| GitDir {
            path: Path::new("/root").join(path),
            no_commits: *no_commits,
        }));
        app
    }

    fn render(app: &App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let mut table = TableState::default();
        terminal
            .draw(|frame| draw(frame, app, &mut table, Path::new("/root"), 0))
            .unwrap();
        let buffer = terminal.backend().buffer();
        buffer
            .content
            .chunks(width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>() + "\n")
            .collect()
    }

    #[test]
    fn lists_relative_paths_and_flags_repositories_without_commits() {
        let mut app = app(&[("site/.git", false), ("photos/.git", true)]);
        app.repos[0].deleted = true;
        let screen = render(&app, 60, 12);
        let line = |text: &str| screen.lines().find(|l| l.contains(text)).unwrap();
        assert!(line("site/.git").contains("> site/.git"));
        assert!(line("site/.git").contains("deleted"));
        assert!(line("photos/.git").contains("no commits"));
        assert!(screen.contains("Scanning... 2 found"));
        assert!(screen.contains("1 of 2"));
        assert!(!screen.contains("/root/site"));
    }

    #[test]
    fn long_paths_keep_their_end() {
        let long = format!("{}/project/.git", "folder/".repeat(20));
        let screen = render(&app(&[(&long, true)]), 50, 10);
        assert!(screen.contains("/project/.git  no commits"), "{screen}");
        assert_eq!(keep_end("abcdef", 4), "…def");
        assert_eq!(keep_end("abcd", 4), "abcd");
        assert_eq!(keep_end("日本語", 5), "…本語");
    }

    #[test]
    fn says_when_nothing_was_found() {
        let mut app = app(&[]);
        assert!(render(&app, 60, 12).contains("Looking for"));
        app.finish_scan();
        assert!(render(&app, 60, 12).contains("No .git folders here"));
    }

    #[test]
    fn prompt_shows_the_full_path_and_what_is_lost() {
        let mut app = app(&[("site/.git", false), ("photos/.git", true)]);
        app.confirming = true;
        let screen = render(&app, 80, 24);
        assert!(screen.contains("/root/site/.git"));
        assert!(screen.contains("permanently deletes"));
        app.selected = 1;
        let screen = render(&app, 80, 24);
        assert!(screen.contains("/root/photos/.git"));
        assert!(screen.contains("has no commits"));
    }

    #[test]
    fn any_terminal_size_works() {
        let mut app = app(&[("site/.git", false), ("photos/.git", true)]);
        for confirming in [false, true] {
            app.confirming = confirming;
            for width in (1..90).step_by(3) {
                for height in (1..40).step_by(2) {
                    render(&app, width, height);
                }
            }
        }
        assert!(render(&app, 39, 20).contains("Window too small"));
        app.repos.clear();
        for size in 1..40 {
            render(&app, size, size);
        }
    }
}
