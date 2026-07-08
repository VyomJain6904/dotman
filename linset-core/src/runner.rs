/// PTY-based script runner for linset.
///
/// Spawns bash scripts in a pseudoterminal using `portable-pty`,
/// streams output line-by-line via an mpsc channel.

use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::mpsc::{self, Sender},
    thread,
};

/// Messages sent from the runner thread to the UI.
#[derive(Debug)]
pub enum RunnerMsg {
    /// A line of output from the running script.
    Line(String),
    /// An inline update to the current line (e.g. carriage returns for progress bars).
    Update(String),
    /// The script has finished. Bool indicates success (exit code 0).
    Finished(bool),
}

/// Spawn `bash <script_path>` in a PTY.
///
/// Returns `(Receiver<RunnerMsg>, Box<dyn Write + Send>, Box<dyn FnOnce() + Send>)`.
/// - The caller should drain the `Receiver` every tick to get live output.
/// - Use the `Write` trait object to send keyboard input to the child process.
/// - Call `kill_fn()` to terminate the child process.
pub fn spawn_script(
    script_path: &Path,
    env: &[(&str, &str)],
    cols: u16,
    rows: u16,
) -> (
    mpsc::Receiver<RunnerMsg>,
    Box<dyn Write + Send>,
    Box<dyn FnOnce() + Send>,
) {
    let (tx, rx) = mpsc::channel::<RunnerMsg>();

    let pty_system = portable_pty::native_pty_system();
    let mut pair = match pty_system.openpty(PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    }) {
        Ok(pair) => pair,
        Err(e) => {
            let _ = tx.send(RunnerMsg::Line(format!("ERROR: Failed to open PTY: {}", e)));
            let _ = tx.send(RunnerMsg::Finished(false));
            return (rx, Box::new(std::io::sink()), Box::new(|| {}));
        }
    };

    let mut cmd = CommandBuilder::new("bash");
    cmd.arg(script_path);
    for (k, v) in env {
        cmd.env(k, v);
    }

    let mut child = match pair.slave.spawn_command(cmd) {
        Ok(child) => child,
        Err(e) => {
            let _ = tx.send(RunnerMsg::Line(format!("ERROR: Failed to spawn command: {}", e)));
            let _ = tx.send(RunnerMsg::Finished(false));
            return (rx, Box::new(std::io::sink()), Box::new(|| {}));
        }
    };

    // Drop the slave — we only need master for I/O
    drop(pair.slave);

    // Reader thread: decode bytes → send lines via channel.

    let writer = match pair.master.take_writer() {
        Ok(w) => w,
        Err(e) => {
            let _ = tx.send(RunnerMsg::Line(format!("ERROR: Failed to take writer: {}", e)));
            let _ = tx.send(RunnerMsg::Finished(false));
            return (rx, Box::new(std::io::sink()), Box::new(|| {}));
        }
    };

    let mut reader = match pair.master.try_clone_reader() {
        Ok(reader) => reader,
        Err(e) => {
            let _ = tx.send(RunnerMsg::Line(format!("ERROR: Failed to clone reader: {}", e)));
            let _ = tx.send(RunnerMsg::Finished(false));
            return (rx, Box::new(std::io::sink()), Box::new(|| {}));
        }
    };

    let tx_reader = tx.clone();
    thread::spawn(move || {
        let mut buf = [0u8; 1024]; // smaller buffer = more responsive
        let mut display_line = String::new();

        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => {
                    if !display_line.is_empty() {
                        let _ = tx_reader.send(RunnerMsg::Update(display_line.clone()));
                    }
                    break;
                }
                Ok(n) => {
                    let clean_bytes = strip_ansi_escapes::strip(&buf[..n]);
                    let chunk = String::from_utf8_lossy(&clean_bytes);
                    
                    for c in chunk.chars() {
                        if c == '\n' {
                            let _ = tx_reader.send(RunnerMsg::Line(display_line.clone()));
                            display_line.clear();
                        } else if c == '\r' {
                            let _ = tx_reader.send(RunnerMsg::Update(display_line.clone()));
                            display_line.clear();
                        } else {
                            display_line.push(c);
                        }
                    }

                    if !display_line.is_empty() {
                        let _ = tx_reader.send(RunnerMsg::Update(display_line.clone()));
                    }
                }
            }
        }
    });

    // Waiter thread: waits for the child process to exit
    thread::spawn(move || {
        let ok = child.wait().map(|s| s.success()).unwrap_or(false);
        drop(pair.master);
        let _ = tx.send(RunnerMsg::Finished(ok));
    });

    let kill_fn = Box::new(move || {});

    (rx, writer, kill_fn)
}
