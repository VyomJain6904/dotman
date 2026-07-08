/// linset — Personal Linux TUI setup tool.
///
/// Automates system setup, app installation, config symlinking,
/// and security tool management across Arch, Fedora, and Debian/Ubuntu.

mod app;
mod event;
mod theme;
mod ui;

use app::App;
use crossterm::{
    event::{self as ct_event, Event, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{
    io::{stdout, Result, Stdout},
    time::Duration,
};

fn main() -> Result<()> {
    // Initialize terminal
    stdout().execute(EnterAlternateScreen)?;
    enable_raw_mode()?;

    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    terminal.clear()?;

    // Create app state
    let mut app = App::new();

    // Run the main event loop
    let result = run(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    terminal.backend_mut().execute(LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

/// Main event loop — poll for events, handle keys, redraw.
/// Uses 50ms poll interval so PTY output updates ~20 fps.
fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>, app: &mut App) -> Result<()> {
    loop {
        // Drain runner output BEFORE drawing
        app.poll_runner();

        // Always redraw to catch runner output updates
        terminal.draw(|frame| ui::draw(frame, app))?;

        // Poll with 50ms timeout for responsive PTY output
        if !ct_event::poll(Duration::from_millis(50))? {
            continue;
        }

        match ct_event::read()? {
            Event::Key(key) => {
                // Only handle Press and Repeat, skip Release events
                if key.kind != KeyEventKind::Press && key.kind != KeyEventKind::Repeat {
                    continue;
                }

                // Handle the key — returns false if we should quit
                if !event::handle_key(app, &key) {
                    return Ok(());
                }
            }
            Event::Resize(_, _) => {
                // Terminal resized — just redraw on next iteration
            }
            _ => continue,
        }
    }
}
