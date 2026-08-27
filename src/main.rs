mod app;
mod scan;
mod treemap;
mod ui;

use app::App;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::{execute, ExecutableCommand};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::env;
use std::io::stdout;
use std::path::PathBuf;
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let target = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    let root = scan::scan(&target);
    let mut app = App::new(root);

    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    let result = run(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(stdout(), LeaveAlternateScreen)?;

    result
}

fn run(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    app: &mut App,
) -> std::io::Result<()> {
    loop {
        let size = terminal.size()?;
        let body_h = (size.height as f64 - 4.0).max(1.0);
        app.refresh_layout(size.width as f64, body_h);

        terminal.draw(|f| ui::draw(f, app))?;

        if app.should_quit {
            return Ok(());
        }

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                handle_key(app, key.code);
            }
        }
    }
}

fn handle_key(app: &mut App, code: KeyCode) {
    if app.confirm_delete {
        match code {
            KeyCode::Char('y') => app.confirm_and_delete(),
            _ => app.cancel_delete(),
        }
        return;
    }

    match code {
        KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
        KeyCode::Char('d') => app.request_delete(),
        KeyCode::Enter | KeyCode::Char('l') | KeyCode::Right => app.enter(),
        KeyCode::Backspace | KeyCode::Char('h') | KeyCode::Left => app.back(),
        KeyCode::Tab | KeyCode::Char('j') | KeyCode::Down => app.move_cursor(1),
        KeyCode::BackTab | KeyCode::Char('k') | KeyCode::Up => app.move_cursor(-1),
        _ => {}
    }
}
