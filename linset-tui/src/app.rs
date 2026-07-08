/// Application state machine for linset TUI.
///
/// Manages 4 modes: Browse, Confirm, Running, Done.
/// Handles navigation stack, multi-select, tab switching, search state,
/// PTY-based script execution, and version cache.

use linset_core::entry::{DirEntry, Entry, ItemEntry, Tab};
use linset_core::os::{detect_os, OsFamily};
use linset_core::runner::{self, RunnerMsg};
use linset_core::tabs::build_tabs;
use linset_core::version;

use crate::theme::Theme;

use std::collections::HashMap;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc;

/// Which panel currently has keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    TabList,
    EntryList,
}

/// The 4 application modes.
pub enum AppMode {
    /// Normal navigation — j/k move, Enter/l go into dir, h/Left go back.
    Browse,

    /// Confirmation overlay — numbered list of items, [y] continue [n] abort.
    Confirm {
        items: Vec<String>,
        scroll: usize,
    },

    Running {
        output: Vec<String>,
        scroll: usize,
        rx: mpsc::Receiver<RunnerMsg>,
        writer: Box<dyn std::io::Write + Send>,
        is_updating: bool,
    },

    /// Command finished — "Press any key" to return to Browse.
    Done {
        output: Vec<String>,
        exit_ok: bool,
    },
}

/// A saved navigation frame for going back up the directory stack.
#[derive(Debug, Clone)]
pub struct NavFrame {
    pub entries: Vec<Entry>,
    pub dir_name: &'static str,
    pub focus_idx: usize,
}

/// Unique identifier for entries in multi-select.
pub type EntryId = &'static str;

/// Main application state.
pub struct App {
    /// Optional toast for theme changes (message, start time)
    pub theme_toast: Option<(String, std::time::Instant)>,
    pub mode: AppMode,
    pub os: OsFamily,
    pub tabs: Vec<Tab>,
    pub current_tab: usize,
    pub focus: Focus,

    /// Navigation stack — each frame stores the parent's entries and cursor position.
    pub nav_stack: Vec<NavFrame>,

    /// Currently visible entries in the right panel.
    pub current_entries: Vec<Entry>,

    /// Index of the focused/highlighted row in the entry list.
    pub focus_idx: usize,

    /// Scroll offset for the entry list.
    pub scroll_offset: usize,

    /// Set of selected entry names for multi-select install.
    pub selected: HashSet<EntryId>,

    /// Whether multi-select mode is active.
    pub multi_select: bool,

    /// Search query string.
    pub search_query: String,

    /// Whether search bar is active (accepting input).
    pub search_active: bool,

    /// Filtered entries when search is active.
    pub search_results: Option<Vec<Entry>>,

    /// Current color theme.
    pub theme: Theme,

    /// Local config repo override (from LINSET_LOCAL_REPO env var).
    /// If set, scripts use this instead of cloning from GitHub.
    pub local_repo_override: Option<PathBuf>,

    /// Cached version check results for Development tab items.
    /// Key: item name, Value: detected version string (None = not installed).
    pub version_cache: HashMap<&'static str, Option<String>>,
    /// Cached configuration status results.
    /// Key: item name, Value: status string (Installed, Missing, Outdated, Conflict)
    pub status_cache: HashMap<String, String>,

    /// Whether version checks have been run for the current tab.
    pub versions_checked: bool,

    /// Path to extracted embedded scripts (cleaned up on Drop).
    pub script_dir: PathBuf,
}

impl App {
    /// Create a new App, detecting OS and loading all tabs.
    pub fn new() -> Self {
        let os = detect_os();
        let tabs = build_tabs();
        let current_entries = tabs[0].entries.clone();

        // Check for local config repo override
        let local_repo_override = std::env::var("LINSET_LOCAL_REPO")
            .ok()
            .map(PathBuf::from)
            .filter(|p| p.is_dir());

        // Extract embedded scripts to temp directory
        let script_dir = linset_core::extract_scripts();

        Self {
            mode: AppMode::Browse,
            os,
            tabs,
            current_tab: 0,
            focus: Focus::EntryList,
            nav_stack: Vec::new(),
            current_entries,
            focus_idx: 0,
            scroll_offset: 0,
            selected: HashSet::new(),
            multi_select: false,
            search_query: String::new(),
            search_active: false,
            search_results: None,
            theme: Theme::default(),
            local_repo_override,
            version_cache: HashMap::new(),
            status_cache: HashMap::new(),
            versions_checked: false,
            theme_toast: None,
            script_dir,
        }
    }

    // ── Navigation ─────────────────────────────────────────────────────

    /// Returns the entries currently being displayed.
    pub fn visible_entries(&self) -> &[Entry] {
        if let Some(ref results) = self.search_results {
            results
        } else {
            &self.current_entries
        }
    }

    /// Whether we're at the root of the current tab.
    pub fn at_root(&self) -> bool {
        self.nav_stack.is_empty()
    }

    /// Total number of visible rows (including ".." if in a subdirectory).
    pub fn visible_row_count(&self) -> usize {
        let entries = self.visible_entries().len();
        if self.at_root() {
            entries
        } else {
            entries + 1
        }
    }

    /// Enter a directory, pushing the current state onto the nav stack.
    pub fn enter_dir(&mut self, dir: &DirEntry) {
        self.nav_stack.push(NavFrame {
            entries: self.current_entries.clone(),
            dir_name: dir.name,
            focus_idx: self.focus_idx,
        });
        self.current_entries = dir.children.clone();
        self.focus_idx = 0;
        self.scroll_offset = 0;
        self.clear_search();
    }

    /// Go back one level in the navigation stack.
    pub fn go_back(&mut self) {
        if let Some(frame) = self.nav_stack.pop() {
            self.current_entries = frame.entries;
            self.focus_idx = frame.focus_idx;
            self.scroll_offset = 0;
            self.clear_search();
        }
    }

    /// Build the breadcrumb string for the current navigation path.
    pub fn breadcrumb(&self) -> String {
        let tab_name = self.tabs[self.current_tab].name;
        if self.nav_stack.is_empty() {
            return tab_name.to_string();
        }
        let mut parts: Vec<&str> = vec![tab_name];
        for frame in &self.nav_stack {
            parts.push(frame.dir_name);
        }
        parts.join("  ›  ")
    }

    /// Get the entry at the given visible row index.
    pub fn entry_at(&self, visible_idx: usize) -> Option<&Entry> {
        let entries = self.visible_entries();
        if self.at_root() {
            entries.get(visible_idx)
        } else if visible_idx == 0 {
            None // ".." entry
        } else {
            entries.get(visible_idx - 1)
        }
    }

    /// Whether the currently focused item is a directory.
    #[allow(dead_code)]
    pub fn focused_is_dir(&self) -> bool {
        matches!(self.entry_at(self.focus_idx), Some(Entry::Dir(_)))
    }

    /// Whether the currently focused item is the ".." back entry.
    pub fn focused_is_up_dir(&self) -> bool {
        !self.at_root() && self.focus_idx == 0
    }

    /// Whether the focused item is a selectable command/item.
    #[allow(dead_code)]
    pub fn focused_is_item(&self) -> bool {
        matches!(self.entry_at(self.focus_idx), Some(Entry::Item(_)))
    }

    // ── Cursor movement ────────────────────────────────────────────────

    pub fn focus_next(&mut self) {
        let count = self.visible_row_count();
        if count == 0 { return; }
        self.focus_idx = (self.focus_idx + 1) % count;
    }

    pub fn focus_prev(&mut self) {
        let count = self.visible_row_count();
        if count == 0 { return; }
        if self.focus_idx == 0 {
            self.focus_idx = count - 1;
        } else {
            self.focus_idx -= 1;
        }
    }

    // ── Tab switching ──────────────────────────────────────────────────

    pub fn next_tab(&mut self) {
        self.current_tab = (self.current_tab + 1) % self.tabs.len();
        self.refresh_tab();
    }

    pub fn prev_tab(&mut self) {
        if self.current_tab == 0 {
            self.current_tab = self.tabs.len() - 1;
        } else {
            self.current_tab -= 1;
        }
        self.refresh_tab();
    }

    #[allow(dead_code)]
    pub fn select_tab(&mut self, idx: usize) {
        if idx < self.tabs.len() {
            self.current_tab = idx;
            self.refresh_tab();
        }
    }

    fn refresh_tab(&mut self) {
        self.current_entries = self.tabs[self.current_tab].entries.clone();
        self.nav_stack.clear();
        self.focus_idx = 0;
        self.scroll_offset = 0;
        self.clear_search();
        self.versions_checked = false;

        // Lazy version check for Development tab
        if self.tabs[self.current_tab].name == "Development" {
            self.check_versions();
        }
    }

    // ── Multi-select ───────────────────────────────────────────────────

    pub fn toggle_multi_select(&mut self) {
        self.multi_select = !self.multi_select;
        if !self.multi_select {
            self.selected.clear();
        }
    }

    pub fn toggle_selection(&mut self) {
        if let Some(Entry::Item(item)) = self.entry_at(self.focus_idx) {
            let name = item.name;
            if self.selected.contains(name) {
                self.selected.remove(name);
            } else {
                self.selected.insert(name);
            }
        }
    }

    pub fn is_selected(&self, name: &str) -> bool {
        self.selected.contains(name)
    }

    // ── Search ─────────────────────────────────────────────────────────

    pub fn activate_search(&mut self) {
        self.search_active = true;
        self.search_query.clear();
    }

    pub fn deactivate_search(&mut self) {
        self.search_active = false;
        self.search_query.clear();
        self.search_results = None;
        self.focus_idx = 0;
    }

    fn clear_search(&mut self) {
        self.search_query.clear();
        self.search_results = None;
    }

    pub fn update_search(&mut self) {
        if self.search_query.is_empty() {
            self.search_results = None;
            self.focus_idx = 0;
            return;
        }
        let query = self.search_query.to_lowercase();
        let results = self.filter_entries(&self.current_entries.clone(), &query);
        self.search_results = Some(results);
        self.focus_idx = 0;
    }

    fn filter_entries(&self, entries: &[Entry], query: &str) -> Vec<Entry> {
        let mut results = Vec::new();
        for entry in entries {
            match entry {
                Entry::Item(item) => {
                    if item.name.to_lowercase().contains(query)
                        || item.desc.to_lowercase().contains(query)
                    {
                        results.push(entry.clone());
                    }
                }
                Entry::Dir(dir) => {
                    let child_results = self.filter_entries(&dir.children, query);
                    if dir.name.to_lowercase().contains(query) || !child_results.is_empty() {
                        results.push(Entry::Dir(DirEntry {
                            name: dir.name,
                            desc: dir.desc,
                            children: if child_results.is_empty() {
                                dir.children.clone()
                            } else {
                                child_results
                            },
                        }));
                    }
                }
            }
        }
        results
    }

    // ── Enter/action handling ──────────────────────────────────────────

    pub fn handle_enter(&mut self) {
        if self.focused_is_up_dir() {
            self.go_back();
            return;
        }

        match self.entry_at(self.focus_idx) {
            Some(Entry::Dir(dir)) => {
                let dir = dir.clone();
                self.enter_dir(&dir);
            }
            Some(Entry::Item(item)) => {
                if !self.selected.is_empty() {
                    let items: Vec<String> =
                        self.selected.iter().map(|s| s.to_string()).collect();
                    self.mode = AppMode::Confirm { items, scroll: 0 };
                } else {
                    self.mode = AppMode::Confirm {
                        items: vec![item.name.to_string()],
                        scroll: 0,
                    };
                }
            }
            None => {}
        }
    }

    pub fn handle_back(&mut self) {
        if self.at_root() {
            self.focus = Focus::TabList;
        } else {
            self.go_back();
        }
    }

    // ── Confirm mode ───────────────────────────────────────────────────

    /// Start running scripts for selected items.
    pub fn start_running(&mut self) {
        if let AppMode::Confirm { ref items, .. } = self.mode {
            // Check if single "Status Check" item — run Rust-native status check
            if items.len() == 1 && items[0] == "Status Check" {
                let _ = self.run_status_check();
                self.mode = AppMode::Browse;
                return;
            }

            let items_clone = items.clone();
            let script_path = self.build_run_script(&items_clone);

            // Use extracted embedded scripts directory
            let script_dir_str = self.script_dir.to_string_lossy().into_owned();

            let mut env: Vec<(&str, String)> = vec![
                ("LINSET_SCRIPT_DIR", script_dir_str),
            ];
            if let Some(ref local) = self.local_repo_override {
                env.push(("LINSET_LOCAL_REPO", local.to_string_lossy().into_owned()));
            }

            let env_refs: Vec<(&str, &str)> = env.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let (cols, rows) = crossterm::terminal::size().unwrap_or((80, 24));
            let pty_cols = cols.saturating_sub(30).max(40);
            let pty_rows = rows.saturating_sub(6).max(10);
            let (rx, writer, _kill) = runner::spawn_script(&script_path, &env_refs, pty_cols, pty_rows);

            self.mode = AppMode::Running {
                output: Vec::new(),
                scroll: 0,
                rx,
                writer,
                is_updating: false,
            };
        }
    }

    /// Abort confirmation and go back to Browse.
    pub fn confirm_no(&mut self) {
        self.mode = AppMode::Browse;
        if !self.multi_select {
            self.selected.clear();
        }
    }

    pub fn confirm_scroll_down(&mut self) {
        if let AppMode::Confirm { ref mut scroll, ref items, .. } = self.mode {
            if *scroll + 1 < items.len() {
                *scroll += 1;
            }
        }
    }

    pub fn confirm_scroll_up(&mut self) {
        if let AppMode::Confirm { ref mut scroll, .. } = self.mode {
            *scroll = scroll.saturating_sub(1);
        }
    }

    // ── Running mode ───────────────────────────────────────────────────

    /// Drain the mpsc channel into output buffer.
    /// Call this every event-loop tick.
    pub fn poll_runner(&mut self) {
        let transition = if let AppMode::Running { ref mut output, ref rx, ref mut is_updating, .. } = &mut self.mode {
            let mut finished = None;
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    RunnerMsg::Line(line) => {
                        if *is_updating && !output.is_empty() {
                            *output.last_mut().unwrap() = line;
                        } else {
                            output.push(line);
                        }
                        *is_updating = false;
                    }
                    RunnerMsg::Update(line) => {
                        if *is_updating && !output.is_empty() {
                            *output.last_mut().unwrap() = line;
                        } else {
                            output.push(line);
                        }
                        *is_updating = true;
                    }
                    RunnerMsg::Finished(ok) => {
                        finished = Some((output.clone(), ok));
                        break;
                    }
                }
            }
            finished
        } else {
            None
        };

        if let Some((output, ok)) = transition {
            self.mode = AppMode::Done { output, exit_ok: ok };
        }
    }

    /// Scroll running output up.
    pub fn running_scroll_up(&mut self) {
        if let AppMode::Running { ref mut scroll, .. } = self.mode {
            *scroll = scroll.saturating_sub(5);
        }
    }

    /// Scroll running output down.
    pub fn running_scroll_down(&mut self) {
        if let AppMode::Running { ref mut scroll, ref output, .. } = self.mode {
            *scroll = (*scroll + 5).min(output.len().saturating_sub(1));
        }
    }

    /// Send input bytes to the running PTY
    pub fn send_pty_input(&mut self, bytes: &[u8]) {
        if let AppMode::Running { ref mut writer, .. } = self.mode {
            let _ = writer.write_all(bytes);
            let _ = writer.flush();
        }
    }

    /// Build the master bash script that handles:
    /// 1. Clone config repo (or use local override)
    /// 2. Run each selected item's script
    /// 3. Post-install verification
    /// 4. Cleanup temp clone
    fn build_run_script(&self, items: &[String]) -> PathBuf {
        let tmp = std::env::temp_dir().join("linset_run.sh");
        let mut s = String::new();

        s.push_str("#!/usr/bin/env bash\nset -e\nEXIT_CODE=0\n\n");
        s.push_str("# Pre-cache sudo credentials (one password prompt)\n");
        s.push_str("echo \"==> Authenticating...\"\n");
        s.push_str("sudo -v || { echo \"✗ Authentication failed\"; exit 1; }\n");
        s.push_str("echo \"✓ Authenticated\"\n\n");
        
        s.push_str("# Keep sudo alive in the background\n");
        s.push_str("while true; do sudo -n true; sleep 60; kill -0 \"$$\" || exit; done 2>/dev/null &\n");
        s.push_str("SUDO_PID=$!\n");
        s.push_str("trap 'kill $SUDO_PID 2>/dev/null' EXIT\n\n");

        // ── Step 1: Resolve config repo ───────────────────────────────
        // Determine if any selected item needs the config repo.
        let item_entries: Vec<Option<ItemEntry>> = items
            .iter()
            .map(|name| self.find_item_by_name(name))
            .collect();
        // An item needs the repo if it has config OR its script is a config script
        let needs_repo = item_entries.iter().any(|e| {
            if let Some(entry) = e {
                entry.has_config
                    || entry.install_script.map(|s| s.starts_with("configs/")).unwrap_or(false)
            } else {
                false
            }
        });
        if needs_repo {
            s.push_str("# Resolve config repo — use local override or clone from GitHub\n");
            s.push_str(&format!(
                r#"if [ -n "$LINSET_LOCAL_REPO" ] && [ -d "$LINSET_LOCAL_REPO" ]; then
    LINSET_REPO="$LINSET_LOCAL_REPO"
    LINSET_CLONED=0
    echo "==> Using local config repo: $LINSET_REPO"
else
    LINSET_TMP_BASE=$(mktemp -d)
    LINSET_REPO="$LINSET_TMP_BASE/Config"
    LINSET_CLONED=1
    # echo "==> Cloning config repo..."
    git clone --depth=1 "{}" "$LINSET_REPO" --quiet
    # echo "✓ Config repo ready"
fi
export LINSET_REPO
echo ""
"#,
                linset_core::GITHUB_CONFIG_REPO
            ));
        } else {
            s.push_str("LINSET_REPO=''\nLINSET_CLONED=0\n\n");
        }

        // ── Step 2: Collect items and find their scripts ──────────────
        let total = items.len();
        for (i, item_name) in items.iter().enumerate() {
            s.push_str(&format!(
                "# ── Item {}: {} ──\n",
                i + 1, item_name
            ));

            if let Some(ref entry) = item_entries[i] {
                if let Some(script) = entry.install_script {
                    s.push_str(&format!(
                        "echo '==> [{}/{}] {}'\n",
                        i + 1, total, item_name
                    ));
                    s.push_str(&format!(
                        "bash \"$LINSET_SCRIPT_DIR/{}\" || {{ echo '✗ Failed: {}'; EXIT_CODE=1; }}\n",
                        script, item_name
                    ));
                } else {
                    s.push_str(&format!(
                        "echo '○  [{}/{}] {} — no install script yet'\n",
                        i + 1, total, item_name
                    ));
                }
            } else {
                s.push_str(&format!(
                    "echo '○  [{}/{}] {} — entry not found'\n",
                    i + 1, total, item_name
                ));
            }
            s.push_str("echo ''\n");
        }

        // ── Step 3: Post-install verification ─────────────────────────
        s.push_str("echo '==> Post-install verification'\n");
        for entry_opt in &item_entries {
            if let Some(entry) = entry_opt {
                if entry.has_config {
                    if let Some(target) = entry.config_target {
                        let expanded = if target.starts_with('~') {
                            format!("$HOME{}", &target[1..])
                        } else {
                            format!("$HOME/.config/{}", target)
                        };
                        s.push_str(&format!(
                            "[ -e \"{}\" ] && echo '✓ config present: {}' || echo '⚠ config missing: {}'\n",
                            expanded, expanded, expanded
                        ));
                    }
                }
            }
        }

        // ── Step 4: Cleanup ───────────────────────────────────────────
        // Only perform cleanup if we actually cloned the repo.
        if needs_repo {
            s.push_str(r#"
# echo ''
# echo '==> Cleanup'
if [ "$LINSET_CLONED" = "1" ]; then
    rm -rf "$LINSET_TMP_BASE"
    # echo '✓ Temporary config clone deleted'
fi
"#);
        }
        s.push_str(r#"
echo ''
if [ "${EXIT_CODE:-0}" = "0" ]; then
    echo '✓ All tasks completed successfully.'
else
    echo '⚠ Some tasks had errors. Check output above.'
    exit 1
fi
"#);

        std::fs::write(&tmp, &s).unwrap_or_else(|e| {
            eprintln!("Failed to write temp script: {}", e);
        });

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut p = std::fs::metadata(&tmp).unwrap().permissions();
            p.set_mode(0o755);
            let _ = std::fs::set_permissions(&tmp, p);
        }

        tmp
    }

    /// Find an ItemEntry by name across ALL tabs (recursive).
    fn find_item_by_name(&self, name: &str) -> Option<ItemEntry> {
        fn search(entries: &[Entry], name: &str) -> Option<ItemEntry> {
            for entry in entries {
                match entry {
                    Entry::Item(item) if item.name == name => return Some(item.clone()),
                    Entry::Dir(dir) => {
                        if let Some(found) = search(&dir.children, name) {
                            return Some(found);
                        }
                    }
                    _ => {}
                }
            }
            None
        }
        // Search current entries first (most common case)
        if let Some(found) = search(&self.current_entries, name) {
            return Some(found);
        }
        // Fall back to searching all tabs
        for tab in &self.tabs {
            if let Some(found) = search(&tab.entries, name) {
                return Some(found);
            }
        }
        None
    }

    // ── Done mode ──────────────────────────────────────────────────────

    pub fn done_return(&mut self) {
        self.mode = AppMode::Browse;
        self.selected.clear();
    }

    // ── Theme ──────────────────────────────────────────────────────────

    pub fn next_theme(&mut self) {
        self.theme.next();
        self.theme_toast = Some((format!("Theme: {}", self.theme.name()), std::time::Instant::now()));
    }

    pub fn prev_theme(&mut self) {
        self.theme.prev();
        self.theme_toast = Some((format!("Theme: {}", self.theme.name()), std::time::Instant::now()));
    }

    /// Get the description of the focused entry.
    pub fn focused_description(&self) -> &str {
        match self.entry_at(self.focus_idx) {
            Some(entry) => entry.desc(),
            None => "",
        }
    }

    // ── Version checking ───────────────────────────────────────────────

    /// Run version checks for all Development tab items that have check_cmd.
    /// Results are cached in version_cache.
    pub fn check_versions(&mut self) {
        if self.versions_checked {
            return;
        }

        fn collect_check_cmds(entries: &[Entry], results: &mut Vec<(&'static str, &'static str)>) {
            for entry in entries {
                match entry {
                    Entry::Item(item) => {
                        if let Some(cmd) = item.check_cmd {
                            results.push((item.name, cmd));
                        }
                    }
                    Entry::Dir(dir) => {
                        collect_check_cmds(&dir.children, results);
                    }
                }
            }
        }

        let mut checks = Vec::new();
        collect_check_cmds(&self.tabs[self.current_tab].entries, &mut checks);

        for (name, cmd) in checks {
            let result = version::check_installed(cmd);
            self.version_cache.insert(name, result);
        }

        self.versions_checked = true;
    }

    #[allow(dead_code)]
    /// Run Rust status check for config items
    pub fn run_status_check(&mut self) -> Result<(), (String, usize)> {
        // Collect entries that have config
        let mut cfg_entries: Vec<(ItemEntry, usize)> = Vec::new();
        // Helper to walk entries recursively
        fn walk(entries: &Vec<Entry>, cfg: &mut Vec<(ItemEntry, usize)>, idx: &mut usize) {
            for e in entries {
                match e {
                    Entry::Item(item) => {
                        if item.has_config && item.config_source.is_some() {
                            cfg.push((item.clone(), *idx));
                        }
                        *idx += 1;
                    }
                    Entry::Dir(dir) => {
                        walk(&dir.children, cfg, idx);
                    }
                }
            }
        }
        let mut i = 0usize;
        for tab in &self.tabs {
            walk(&tab.entries, &mut cfg_entries, &mut i);
        }

        for (entry, _idx) in cfg_entries.iter() {
            let src = entry.config_source.unwrap();
            let dst = entry.config_target.unwrap_or_default();
            // Expand ~ in dst
            let dst_path = if dst.starts_with('~') {
                format!("$HOME{}", &dst[1..])
            } else {
                format!("$HOME/.config/{}", dst)
            };
            // Check status using simple commands.
            // We just check if the destination is a symlink or file.
            let script = format!(
                r#"if [ -L "{}" ]; then
    echo "Installed"
elif [ -e "{}" ]; then
    echo "Conflict"
else
    echo "Missing"
fi"#,
                dst_path, dst_path
            );
            let output = std::process::Command::new("bash")
                .arg("-c")
                .arg(&script)
                .output()
                .map_err(|e| (format!("Failed to run status check: {}", e), 0))?;
            let out = String::from_utf8_lossy(&output.stdout).trim().to_string();
            self.status_cache.insert(entry.name.to_string(), out);
        }
        Ok(())
    }

    /// Get the cached installed version for an item, if available.
    pub fn get_installed_version(&self, name: &str) -> Option<&Option<String>> {
        self.version_cache.get(name)
    }
}

impl Drop for App {
    fn drop(&mut self) {
        // Clean up extracted scripts temp directory
        if self.script_dir.exists() {
            std::fs::remove_dir_all(&self.script_dir).ok();
        }
    }
}
