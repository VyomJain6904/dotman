/// Keyboard event handling for linset TUI.
///
/// Dispatches key events based on the current AppMode and Focus state.
/// Returns false when the application should exit.

use crate::app::{App, AppMode, Focus};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Handle a key event. Returns `false` if the app should quit.
pub fn handle_key(app: &mut App, key: &KeyEvent) -> bool {
    // Global quit: q or Ctrl-c in Browse mode (not during search)
    if matches!(app.mode, AppMode::Browse) && !app.search_active {
        if key.code == KeyCode::Char('q')
            || (key.modifiers.contains(KeyModifiers::CONTROL)
                && key.code == KeyCode::Char('c'))
        {
            return false;
        }
    }

    // Ctrl-c always quits from Confirm mode too
    if matches!(app.mode, AppMode::Confirm { .. })
        && key.modifiers.contains(KeyModifiers::CONTROL)
        && key.code == KeyCode::Char('c')
    {
        return false;
    }

    match &app.mode {
        AppMode::Browse => {
            if app.search_active {
                handle_search_key(app, key);
            } else {
                match app.focus {
                    Focus::TabList => handle_tab_list_key(app, key),
                    Focus::EntryList => handle_entry_list_key(app, key),
                }
            }
        }
        AppMode::Confirm { .. } => handle_confirm_key(app, key),
        AppMode::Running { .. } => handle_running_key(app, key),
        AppMode::Done { .. } => handle_done_key(app, key),
    }

    true
}

/// Handle keys when the search bar is active.
fn handle_search_key(app: &mut App, key: &KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            app.deactivate_search();
        }
        KeyCode::Enter => {
            // Accept search and switch focus to entry list
            app.search_active = false;
            app.focus = Focus::EntryList;
            if app.visible_row_count() > 0 {
                app.focus_idx = 0;
            }
        }
        KeyCode::Backspace => {
            app.search_query.pop();
            app.update_search();
        }
        KeyCode::Char(c) => {
            app.search_query.push(c);
            app.update_search();
        }
        _ => {}
    }
}

/// Handle keys when the tab list has focus.
fn handle_tab_list_key(app: &mut App, key: &KeyEvent) {
    match key.code {
        // Navigate tabs
        KeyCode::Char('j') | KeyCode::Down => {
            app.next_tab();
        }
        KeyCode::Char('k') | KeyCode::Up => {
            app.prev_tab();
        }
        // Enter entry list
        KeyCode::Enter | KeyCode::Char('l') | KeyCode::Right => {
            app.focus = Focus::EntryList;
        }
        // Tab cycling
        KeyCode::Tab => app.next_tab(),
        KeyCode::BackTab => app.prev_tab(),
        // Theme cycling
        KeyCode::Char('t') => app.next_theme(),
        KeyCode::Char('T') => app.prev_theme(),
        // Actions guide
        KeyCode::Char('g') | KeyCode::Char('G') => {
            // Phase 2: show keybindings guide overlay
        }
        // Multi-select toggle
        KeyCode::Char('v') | KeyCode::Char('V') => {
            app.toggle_multi_select();
        }
        // Search
        KeyCode::Char('/') => {
            app.activate_search();
        }
        _ => {}
    }
}

/// Handle keys when the entry list has focus.
fn handle_entry_list_key(app: &mut App, key: &KeyEvent) {
    match key.code {
        // Navigate entries
        KeyCode::Char('j') | KeyCode::Down => app.focus_next(),
        KeyCode::Char('k') | KeyCode::Up => app.focus_prev(),

        // Enter directory or run/select item
        KeyCode::Enter | KeyCode::Char('l') | KeyCode::Right => {
            app.handle_enter();
        }

        // Go back
        KeyCode::Char('h') | KeyCode::Left => {
            app.handle_back();
        }

        // Multi-select toggle
        KeyCode::Char('v') | KeyCode::Char('V') => {
            app.toggle_multi_select();
        }

        // Select/deselect item (always works)
        KeyCode::Char(' ') => {
            app.toggle_selection();
        }

        // Tab cycling
        KeyCode::Tab => app.next_tab(),
        KeyCode::BackTab => app.prev_tab(),

        // Search
        KeyCode::Char('/') => {
            app.activate_search();
        }

        // Theme cycling
        KeyCode::Char('t') => app.next_theme(),
        KeyCode::Char('T') => app.prev_theme(),

        // Actions guide
        KeyCode::Char('g') | KeyCode::Char('G') => {
            // Phase 2: show keybindings guide overlay
        }

        _ => {}
    }
}

/// Handle keys in the confirmation overlay.
fn handle_confirm_key(app: &mut App, key: &KeyEvent) {
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
            app.start_running();
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc | KeyCode::Char('q') => {
            app.confirm_no();
        }
        KeyCode::Char('j') | KeyCode::Down => {
            app.confirm_scroll_down();
        }
        KeyCode::Char('k') | KeyCode::Up => {
            app.confirm_scroll_up();
        }
        _ => {}
    }
}

/// Handle keys during command execution.
fn handle_running_key(app: &mut App, key: &KeyEvent) {
    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            // Kill child and transition to Done with failure
            let output = if let AppMode::Running { ref output, .. } = app.mode {
                let mut out = output.clone();
                out.push("\n✗ Command killed by user.".to_string());
                out
            } else {
                vec!["Command killed.".to_string()]
            };
            app.mode = AppMode::Done {
                output,
                exit_ok: false,
            };
        }
        KeyCode::PageUp => app.running_scroll_up(),
        KeyCode::PageDown => app.running_scroll_down(),
        KeyCode::Char(c) => app.send_pty_input(c.to_string().as_bytes()),
        KeyCode::Enter => app.send_pty_input(b"\n"),
        KeyCode::Backspace => app.send_pty_input(&[0x7f]),
        KeyCode::Tab => app.send_pty_input(b"\t"),
        _ => {}
    }
}

/// Handle keys when a command is done — any key returns to Browse.
fn handle_done_key(app: &mut App, _key: &KeyEvent) {
    app.done_return();
}
