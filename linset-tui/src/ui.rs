/// ratatui UI layout for linset TUI.
///
/// 5-panel layout matching linutil:
///   topbar | search | tab list (left) + right panel (rhead + breadcrumb + entries + desc) | footer

use crate::app::{App, AppMode, Focus};

use linset_core::entry::Entry;

use ratatui::{
    prelude::*,
    symbols::border,
    widgets::{Block, Clear, List, ListItem, ListState, Padding, Paragraph, Wrap},
};

const LIST_HIGHLIGHT_SYMBOL: &str = "> ";
const TITLE: &str = " LINSET ";

fn bottom_center_rect(width: u16, height: u16, area: Rect) -> Rect {
    let x = (area.width.saturating_sub(width)) / 2;
    let y = (area.height.saturating_sub(height)) / 2;
    Rect::new(x, y, width, height)
}

/// Main draw function — dispatches to sub-panels.
pub fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();

    // Set the background color
    let bg_block = Block::default().style(Style::default().bg(app.theme.bg()));
    f.render_widget(bg_block, area);

    // Outer layout: topbar | search | body | footer
    let outer = Layout::vertical([
        Constraint::Length(1), // topbar
        Constraint::Length(3), // search bar
        Constraint::Min(0),    // main body
        Constraint::Length(3), // footer
    ])
    .split(area);

    // Body: left tab list | right panel
    let body = Layout::horizontal([
        Constraint::Min(28),   // left tab list
        Constraint::Percentage(100), // right panel
    ])
    .split(outer[2]);

    // Right panel: rhead | breadcrumb | entry list | description
    let right = Layout::vertical([
        Constraint::Length(1), // rhead: "LINSET ─── FLAGS"
        Constraint::Length(1), // breadcrumb bar
        Constraint::Min(0),    // entry list
        Constraint::Length(2), // description bar
    ])
    .split(body[1]);

    draw_topbar(f, app, outer[0]);
    draw_search(f, app, outer[1]);
    draw_tab_list(f, app, body[0]);
    draw_rhead(f, app, right[0]);
    draw_breadcrumb(f, app, right[1]);
    draw_entries(f, app, right[2]);
    draw_description(f, app, right[3]);
    draw_footer(f, app, outer[3]);

    // Overlays drawn on top
    match &app.mode {
        AppMode::Confirm { .. } => {
            draw_confirm_overlay(f, app, f.area());
        }
        AppMode::Running { .. } | AppMode::Done { .. } => {
            draw_running_panel(f, app, body[1]);
        }
        _ => {}
    }
    // Toast: theme change notification
    if let Some((msg, when)) = &app.theme_toast {
        if when.elapsed().as_secs_f32() < 2.0 {
            let toast_area = bottom_center_rect(30, 3, f.area());
            let block = Block::bordered()
                .border_set(border::PLAIN)
                .border_style(Style::default().fg(app.theme.border_color()))
                .style(Style::default().bg(app.theme.surface()));
            let para = Paragraph::new(msg.clone())
                .style(Style::default().fg(app.theme.text_color()))
                .alignment(Alignment::Center)
                .block(block);
            f.render_widget(Clear, toast_area);
            f.render_widget(para, toast_area);
        }
    }
}

/// Top bar: "linset v0.1.0" left, OS pill right.
fn draw_topbar(f: &mut Frame, app: &App, area: Rect) {
    let version_text = format!(" linset v{}", env!("CARGO_PKG_VERSION"));
    let os_text = format!(" {} ", app.os.label());

    let left = Span::styled(
        version_text,
        Style::default()
            .fg(app.theme.text_color())
            .bold(),
    );
    let right = Span::styled(
        os_text,
        Style::default()
            .fg(app.theme.cmd_color())
            .bold(),
    );

    // Build a line with left and right parts
    let spacer_width = area.width.saturating_sub(
        left.width() as u16 + right.width() as u16,
    );
    let spacer = Span::raw(" ".repeat(spacer_width as usize));

    let line = Line::from(vec![left, spacer, right]);
    let para = Paragraph::new(line).style(Style::default().bg(app.theme.surface()));
    f.render_widget(para, area);
}

/// Search bar with border.
fn draw_search(f: &mut Frame, app: &App, area: Rect) {
    let is_active = app.search_active;
    let border_color = if is_active {
        app.theme.focused_border()
    } else {
        app.theme.border_color()
    };

    let search_text = if app.search_query.is_empty() && !is_active {
        "Type / to search...".to_string()
    } else {
        format!("/{}", app.search_query)
    };

    let text_style = if app.search_query.is_empty() && !is_active {
        Style::default().fg(app.theme.unfocused_color())
    } else {
        Style::default().fg(app.theme.text_color())
    };

    let block = Block::bordered()
        .border_set(border::PLAIN)
        .border_style(Style::default().fg(border_color))
        .title(" Search ")
        .title_style(Style::default().fg(app.theme.tab_color()).bold())
        .padding(Padding::horizontal(1))
        .style(Style::default().bg(app.theme.bg()));

    let para = Paragraph::new(Span::styled(search_text, text_style)).block(block);
    f.render_widget(para, area);
}

/// Left tab list panel.
fn draw_tab_list(f: &mut Frame, app: &mut App, area: Rect) {
    let tab_focused = app.focus == Focus::TabList;
    let border_color = if tab_focused {
        app.theme.focused_border()
    } else {
        app.theme.border_color()
    };

    let block = Block::bordered()
        .border_set(border::PLAIN)
        .border_style(Style::default().fg(border_color))
        .padding(Padding::horizontal(1))
        .style(Style::default().bg(app.theme.bg()));

    let items: Vec<ListItem> = app
        .tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            let style = if i == app.current_tab {
                Style::default()
                    .fg(app.theme.tab_color())
                    .bold()
            } else {
                Style::default().fg(app.theme.text_color())
            };
            ListItem::new(Line::styled(tab.name, style))
        })
        .collect();

    let highlight_style = if tab_focused {
        Style::default()
            .bg(app.theme.focused_color())
            .fg(app.theme.text_color())
            .bold()
    } else {
        Style::default()
            .fg(app.theme.tab_color())
            .bold()
    };

    let mut list_state = ListState::default().with_selected(Some(app.current_tab));
let list = List::new(items)
    .block(block)
    .highlight_style(highlight_style)
    .highlight_symbol(app.theme.tab_icon());

f.render_stateful_widget(list, area, &mut list_state);
}

/// Right panel header: "LINSET ─── FLAGS" spanning the width.
fn draw_rhead(f: &mut Frame, app: &App, area: Rect) {
    let left = " LINSET ";
    let right = " FLAGS ";

    // Selection count badge — placed before filler so it's always visible
    let badge_text = if !app.selected.is_empty() {
        format!(" [{}] ", app.selected.len())
    } else {
        String::new()
    };

    let fixed_width = left.len() + badge_text.len() + right.len();
    let fill_width = area.width.saturating_sub(fixed_width as u16);
    let filler = "─".repeat(fill_width as usize);

    let mut spans = vec![
        Span::styled(left, Style::default().fg(app.theme.text_color()).bold()),
    ];
    if !badge_text.is_empty() {
        spans.push(Span::styled(badge_text, Style::default().fg(app.theme.success_color()).bold()));
    }
    spans.push(Span::styled(filler, Style::default().fg(app.theme.border_color())));
    spans.push(Span::styled(right, Style::default().fg(app.theme.flag_color()).bold()));

    let line = Line::from(spans);
    let para = Paragraph::new(line).style(Style::default().bg(app.theme.surface()));
    f.render_widget(para, area);
}

/// Breadcrumb bar showing current navigation path.
fn draw_breadcrumb(f: &mut Frame, app: &App, area: Rect) {
    let bc = app.breadcrumb();
    let span = Span::styled(
        format!(" {}", bc),
        Style::default().fg(app.theme.unfocused_color()),
    );
    let para = Paragraph::new(Line::from(span)).style(Style::default().bg(app.theme.bg()));
    f.render_widget(para, area);
}

/// Main entry list panel.
fn draw_entries(f: &mut Frame, app: &mut App, area: Rect) {
    let list_focused = app.focus == Focus::EntryList && matches!(app.mode, AppMode::Browse);

    let border_color = if list_focused {
        app.theme.focused_border()
    } else {
        app.theme.border_color()
    };

    let title = if app.multi_select {
        format!("{TITLE}[Multi-Select] ")
    } else {
        TITLE.to_string()
    };

    let block = Block::bordered()
        .border_set(border::PLAIN)
        .border_style(Style::default().fg(border_color))
        .title(title)
        .title_style(Style::default().fg(app.theme.text_color()).bold())
        .padding(Padding::horizontal(1))
        .style(Style::default().bg(app.theme.bg()));

    let inner_width = block.inner(area).width as usize;
    let content_width = inner_width.saturating_sub(LIST_HIGHLIGHT_SYMBOL.len());

    let mut items: Vec<ListItem> = Vec::new();

    // Add ".." entry if not at root
    if !app.at_root() {
        items.push(ListItem::new(
            Line::styled(
                format!("{}  ..", app.theme.dir_icon()),
                Style::default().fg(app.theme.dir_color()),
            ),
        ));
    }

    // Add all visible entries
    let entries = app.visible_entries().to_vec();
    for entry in &entries {
        let item = render_entry(app, entry, content_width);
        items.push(item);
    }

    let highlight_style = if list_focused {
        Style::default()
            .bg(app.theme.focused_color())
            .fg(app.theme.text_color())
            .bold()
    } else {
        Style::default()
    };

    let highlight_symbol = if list_focused {
        LIST_HIGHLIGHT_SYMBOL
    } else {
        "  "
    };

    let mut list_state = ListState::default().with_selected(Some(app.focus_idx));
    let list = List::new(items)
        .block(block)
        .highlight_style(highlight_style)
        .highlight_symbol(highlight_symbol)
        .scroll_padding(1);

    f.render_stateful_widget(list, area, &mut list_state);
}

/// Render a single entry as a ListItem with proper formatting.
fn render_entry<'a>(app: &App, entry: &Entry, content_width: usize) -> ListItem<'a> {
    match entry {
        Entry::Dir(dir) => {
            let text = format!("{}  {}", app.theme.dir_icon(), dir.name);
            ListItem::new(Line::styled(
                text,
                Style::default().fg(app.theme.dir_color()),
            ))
        }
        Entry::Item(item) => {
            let is_selected = app.is_selected(item.name);
            let select_indicator = if is_selected {
                app.theme.multi_select_icon()
            } else {
                ""
            };

            // Build left side: "[*]  Name *"
            let left_content = format!("{}  {}{}", app.theme.cmd_icon(), item.name, select_indicator);

            // Build badges
            let mut badges = String::new();
            if item.has_config {
                badges.push_str(" ⚙ cfg");
            }
            if item.has_debloat {
                badges.push_str(" ⚡");
            }
            if let Some(ver) = item.version {
                badges.push_str(&format!("  {}", ver));
            }

            // Build right side: flags
            let right_content = if item.flags.is_empty() {
                String::new()
            } else {
                format!("{} ", item.flags)
            };

            // Calculate spacing
            let used = left_content.len() + badges.len() + right_content.len();
            let _center_space = if content_width > used {
                " ".repeat(content_width - used)
            } else {
                " ".to_string()
            };

            // Build the line with colored spans
            let mut spans: Vec<Span<'a>> = Vec::new();

            // Tag
            let tag_color = app.theme.cmd_color();
            spans.push(Span::styled(
                format!("{}  ", app.theme.cmd_icon()),
                Style::default().fg(tag_color),
            ));

            // Name
            let name_style = if is_selected {
                Style::default().fg(app.theme.text_color()).bold()
            } else {
                Style::default().fg(app.theme.text_color())
            };
            spans.push(Span::styled(item.name.to_string(), name_style));

            // Selection indicator
            if is_selected {
                spans.push(Span::styled(
                    app.theme.multi_select_icon().to_string(),
                    Style::default().fg(app.theme.selected_color()).bold(),
                ));
            }

            // Badges
            if item.has_config {
                spans.push(Span::styled(
                    " ⚙ cfg".to_string(),
                    Style::default().fg(app.theme.cmd_color()),
                ));
                // Status cache badge: ● ○ ⚠ ↯
                if let Some(status) = app.status_cache.get(item.name) {
                    let (symbol, color) = match status.as_str() {
                        "Installed" => ("●", app.theme.success_color()),
                        "Missing" => ("○", app.theme.unfocused_color()),
                        "Outdated" => ("⚠", app.theme.flag_color()),
                        "Conflict" => ("↯", app.theme.fail_color()),
                        _ => ("?", app.theme.unfocused_color()),
                    };
                    spans.push(Span::styled(
                        format!(" {}", symbol),
                        Style::default().fg(color),
                    ));
                }
            }
            if item.has_debloat {
                spans.push(Span::styled(
                    " ⚡".to_string(),
                    Style::default().fg(app.theme.dir_color()),
                ));
            }
            if let Some(ver) = item.version {
                spans.push(Span::styled(
                    format!("  {}", ver),
                    Style::default().fg(app.theme.dir_color()),
                ));

                // Show installed version status if available
                if let Some(installed) = app.get_installed_version(item.name) {
                    match installed {
                        Some(v) => {
                            spans.push(Span::styled(
                                format!("  ✓ {}", v),
                                Style::default().fg(app.theme.selected_color()),
                            ));
                        }
                        None => {
                            spans.push(Span::styled(
                                "  ○ not installed".to_string(),
                                Style::default().fg(app.theme.unfocused_color()),
                            ));
                        }
                    }
                }
            }

            // Spacer + flags
            let current_len: usize = spans.iter().map(|s| s.width()).sum();
            let remaining = content_width.saturating_sub(current_len + right_content.len());
            spans.push(Span::raw(" ".repeat(remaining)));

            if !item.flags.is_empty() {
                spans.push(Span::styled(
                    format!("{} ", item.flags),
                    Style::default().fg(app.theme.flag_color()),
                ));
            }

            ListItem::new(Line::from(spans))
        }
    }
}


// duplicate removed
/// Description bar at the bottom of the right panel.
fn draw_description(f: &mut Frame, app: &App, area: Rect) {
    let desc = app.focused_description();

    let top_border = "─".repeat(area.width as usize);
    let desc_line = if desc.is_empty() {
        Line::styled(
            top_border.clone(),
            Style::default().fg(app.theme.border_color()),
        )
    } else {
        Line::styled(
            top_border.clone(),
            Style::default().fg(app.theme.border_color()),
        )
    };

    let desc_text = Line::styled(
        format!(" {} ", desc),
        Style::default().fg(app.theme.unfocused_color()),
    )
    .centered();

    let text = Text::from(vec![desc_line, desc_text]);
    let para = Paragraph::new(text).style(Style::default().bg(app.theme.bg()));
    f.render_widget(para, area);
}

/// Footer showing keybindings for the current mode.
fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    let (label, keys) = get_keybinds(app);

    let block = Block::bordered()
        .border_set(border::PLAIN)
        .border_style(Style::default().fg(app.theme.border_color()))
        .title(format!(" {} ", label))
        .title_style(Style::default().fg(app.theme.tab_color()).bold().italic())
        .padding(Padding::horizontal(1))
        .style(Style::default().bg(app.theme.bg()));

    let spans: Vec<Span> = keys
        .iter()
        .enumerate()
        .flat_map(|(i, (action, key))| {
            let mut v = Vec::new();
            if i > 0 {
                v.push(Span::styled(
                    " │ ",
                    Style::default().fg(app.theme.border_color()),
                ));
            }
            v.push(Span::styled(
                format!("{}", key),
                Style::default().fg(app.theme.cmd_color()).bold(),
            ));
            v.push(Span::styled(
                format!(" {}", action),
                Style::default().fg(app.theme.unfocused_color()),
            ));
            v
        })
        .collect();

    let line = Line::from(spans);
    let para = Paragraph::new(line).block(block);
    f.render_widget(para, area);
}

/// Get keybindings for the current mode and focus.
fn get_keybinds(app: &App) -> (&str, Vec<(&str, &str)>) {
    match &app.mode {
        AppMode::Browse => {
            if app.search_active {
                (
                    "Search bar",
                    vec![("Abort", "Esc"), ("Search", "Enter")],
                )
            } else {
                match app.focus {
                    Focus::TabList => (
                        "Tab list",
                        vec![
                            ("Navigate", "j/k"),
                            ("Select", "Enter"),
                            ("Next tab", "Tab"),
                            ("Theme", "t/T"),
                            ("Quit", "q"),
                        ],
                    ),
Focus::EntryList => (
                         "Command list",
                         vec![
                             ("Navigate", "j/k"),
                             ("Enter/Run", "l"),
                             ("Back", "h"),
                             ("Select/Deselect", "Space"),
                             ("Multi-select", "v"),
                             ("Search", "/"),
                             ("Theme", "t/T"),
                             ("Quit", "q"),
                         ],
                     ),
                }
            }
        }
        AppMode::Confirm { .. } => (
            "Confirmation prompt",
            vec![
                ("Confirm", "y"),
                ("Abort", "n"),
                ("Scroll", "j/k"),
            ],
        ),
        AppMode::Running { .. } => (
            "Running command",
            vec![
                ("Kill", "Ctrl-c"),
                ("Scroll", "PgUp/PgDn"),
            ],
        ),
        AppMode::Done { .. } => (
            "Command finished",
            vec![("Continue", "any key")],
        ),
    }
}


// duplicate removed
/// Draw the confirm overlay centered on screen.
fn draw_confirm_overlay(f: &mut Frame, app: &App, area: Rect) {
    // Calculate overlay size (40% of screen, min 30 cols)
    let width = (area.width * 40 / 100).max(30).min(area.width - 4);
    let height = (area.height * 40 / 100).max(10).min(area.height - 4);

    let x = (area.width - width) / 2;
    let y = (area.height - height) / 2;
    let overlay_area = Rect::new(x, y, width, height);

    // Clear the area behind the overlay
    f.render_widget(Clear, overlay_area);

    let block = Block::bordered()
        .border_set(border::PLAIN)
        .border_style(Style::default().fg(app.theme.focused_border()))
        .title(" CONFIRM SELECTIONS ")
        .title_style(Style::default().fg(app.theme.tab_color()).bold())
        .title_alignment(Alignment::Center)
        .title_bottom(
            Line::from(vec![
                Span::raw(" ["),
                Span::styled("y", Style::default().fg(app.theme.success_color())),
                Span::raw("] continue ["),
                Span::styled("n", Style::default().fg(app.theme.fail_color())),
                Span::raw("] abort "),
            ])
            .centered(),
        )
        .style(Style::default().bg(app.theme.bg()));

    if let AppMode::Confirm { items, scroll } = &app.mode {
        let max_digits = format!("{}", items.len()).len();
        let list_items: Vec<ListItem> = items
            .iter()
            .enumerate()
            .skip(*scroll)
            .map(|(i, name)| {
                let num = format!("{:>width$}. {}", i + 1, name, width = max_digits);
                ListItem::new(Line::styled(
                    num,
                    Style::default().fg(app.theme.text_color()),
                ))
            })
            .collect();

        let list = List::new(list_items).block(block);
        f.render_widget(list, overlay_area);
    }
}


// duplicate removed
/// Draw the running/done panel.
fn draw_running_panel(f: &mut Frame, app: &App, area: Rect) {
    let (title, border_color, content, is_done) = match &app.mode {
        AppMode::Running { output, .. } => (
            " RUNNING COMMAND ",
            app.theme.focused_border(),
            output.clone(),
            false,
        ),
        AppMode::Done { output, exit_ok } => (
            if *exit_ok { " ✓ DONE " } else { " ✗ FAILED " },
            if *exit_ok { app.theme.success_color() } else { app.theme.fail_color() },
            output.clone(),
            true,
        ),
        _ => return,
    };

    f.render_widget(Clear, area);

    let block = Block::bordered()
        .border_set(border::PLAIN)
        .border_style(Style::default().fg(border_color))
        .title(Line::styled(title, Style::default().fg(border_color).bold()).centered())
        .style(Style::default().bg(app.theme.bg()));

    let inner = block.inner(area);

    // Split inner: output area + hint line
    let chunks = Layout::vertical([
        Constraint::Min(0),    // scrollable output
        Constraint::Length(1), // hint
    ])
    .split(inner);

    // Convert content into Text with colored spans
    let mut text_lines = Vec::new();
    let mut total_lines = 0u16;
    let w = inner.width.max(1) as usize;

    for line in &content {
        // Calculate wrapped lines
        total_lines += ((line.chars().count() + w.saturating_sub(1)) / w).max(1) as u16;

        let style = if line.starts_with("==>") {
            Style::default().fg(app.theme.cmd_color()).bold()
        } else if line.contains('✓') {
            Style::default().fg(app.theme.success_color())
        } else if line.contains('✗') || line.contains("ERROR") || line.contains("error:") {
            Style::default().fg(app.theme.fail_color())
        } else if line.contains("WARN") || line.contains("warning:") {
            Style::default().fg(app.theme.flag_color())
        } else {
            Style::default().fg(app.theme.text_color())
        };
        text_lines.push(Line::styled(line.as_str(), style));
    }

    let p = Paragraph::new(text_lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((total_lines.saturating_sub(inner.height), 0));
    
    f.render_widget(p, area);

    // If we're waiting for sudo password (or anytime during running),
    // set the cursor to the end of the last line so the user knows they can type.
    if !is_done && !content.is_empty() {
        let last_line = content.last().unwrap();
        // Since paragraph wraps, calculating the exact Y coordinate is trickier,
        // but for sudo prompt it's usually on the last line which won't wrap.
        let x = inner.x + (last_line.chars().count() as u16).min(inner.width.saturating_sub(1));
        // Y is based on how many lines we are currently rendering.
        // List draws from top to bottom.
        let visible_lines = (content.len() as u16).min(chunks[0].height);
        let y = chunks[0].y + visible_lines.saturating_sub(1);
        f.set_cursor(x, y);
    }

    // Hint line
    let hint = if is_done {
        "Press any key to return"
    } else {
        "Ctrl-C kill │ PgUp/PgDn scroll"
    };
    let hint_para = Paragraph::new(hint)
        .style(Style::default().fg(app.theme.unfocused_color()))
        .alignment(Alignment::Center);
    f.render_widget(hint_para, chunks[1]);
}
