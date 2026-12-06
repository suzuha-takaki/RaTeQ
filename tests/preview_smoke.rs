#![cfg(any(target_os = "macos", target_os = "linux"))]

use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    ptr, thread,
    time::{Duration, Instant},
};
use unicode_width::UnicodeWidthChar;

const ROWS: usize = 24;
const COLUMNS: usize = 80;
const TIMEOUT: Duration = Duration::from_secs(10);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = env::temp_dir().join(format!(
            "rateq-preview-{}-{:x}",
            std::process::id(),
            fastrand::u64(..)
        ));
        fs::create_dir(&path).unwrap();
        let fixture = Self(path);
        fs::write(fixture.0.join("source.txt"), r"\frac{1}{2}").unwrap();
        fixture
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn open_terminal() -> io::Result<(File, File)> {
    let (mut master, mut slave) = (-1, -1);
    let mut size = libc::winsize {
        ws_row: ROWS as u16,
        ws_col: COLUMNS as u16,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: openpty writes two owned file descriptors on success.
    unsafe {
        if libc::openpty(
            &mut master,
            &mut slave,
            ptr::null_mut(),
            ptr::null_mut(),
            &mut size,
        ) == -1
        {
            return Err(io::Error::last_os_error());
        }
        let files = (File::from_raw_fd(master), File::from_raw_fd(slave));
        for fd in [master, slave] {
            if libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) == -1 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(files)
    }
}

struct Terminal {
    child: Child,
    master: File,
    output: Vec<u8>,
}

impl Terminal {
    fn spawn(binary: &Path, directory: &Path, single: bool) -> io::Result<Self> {
        let (master, slave) = open_terminal()?;
        let mut command = Command::new(binary);
        if single {
            command.arg("--single");
        }
        command
            .arg("source.txt")
            .current_dir(directory)
            .env_clear()
            .env("TERM", "xterm")
            .stdin(Stdio::from(slave.try_clone()?))
            .stdout(Stdio::from(slave.try_clone()?))
            .stderr(Stdio::from(slave));
        // SAFETY: Only terminal syscalls run between fork and exec.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() == -1
                    || libc::ioctl(libc::STDIN_FILENO, libc::TIOCSCTTY as _, 0) == -1
                {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        Ok(Self {
            child: command.spawn()?,
            master,
            output: Vec::new(),
        })
    }

    fn send(&mut self, keys: &[u8]) {
        self.master.write_all(keys).unwrap();
    }

    fn read(&mut self) -> io::Result<bool> {
        let mut event = libc::pollfd {
            fd: self.master.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: poll borrows one descriptor for the duration of the call.
        match unsafe { libc::poll(&mut event, 1, 50) } {
            -1 => {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    return Ok(true);
                }
                return Err(error);
            }
            0 => return Ok(true),
            _ => {}
        }
        let mut buffer = [0; 8192];
        match self.master.read(&mut buffer) {
            Ok(0) => Ok(false),
            Ok(count) => {
                self.output.extend_from_slice(&buffer[..count]);
                Ok(true)
            }
            Err(error) if error.raw_os_error() == Some(libc::EIO) => Ok(false),
            Err(error) => Err(error),
        }
    }

    fn expect(&mut self, text: &str) {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let screen = self.screen();
            if screen.contains(text) {
                return;
            }
            assert!(
                Instant::now() < deadline && self.read().unwrap(),
                "Expected {text:?}\n{screen}"
            );
        }
    }

    fn expect_clean_exit(&mut self) {
        let deadline = Instant::now() + TIMEOUT;
        while Instant::now() < deadline {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(
                    status.success(),
                    "RaTeQ exited with {status}\n{}",
                    self.screen()
                );
                return;
            }
            if !self.read().unwrap() {
                thread::sleep(Duration::from_millis(10));
            }
        }
        panic!("RaTeQ did not exit\n{}", self.screen());
    }

    fn screen(&self) -> String {
        // Ratatui sends changed cells. Replay the cursor and text operations used by this test.
        let mut cells = [[' '; COLUMNS]; ROWS];
        let (mut row, mut col, mut previous) = (0usize, 0usize, ' ');
        let output = String::from_utf8_lossy(&self.output);
        let mut chars = output.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' && chars.next_if_eq(&'[').is_some() {
                let mut args = String::new();
                let command = loop {
                    match chars.next() {
                        Some(byte @ '@'..='~') => break byte,
                        Some(byte) => args.push(byte),
                        None => break '\0',
                    }
                };
                let mut args = args.split(';').map(|arg| arg.parse::<usize>().unwrap_or(0));
                let first = args.next().unwrap_or(0);
                let step = first.max(1);
                match command {
                    'H' | 'f' => {
                        row = step - 1;
                        col = args.next().unwrap_or(0).max(1) - 1;
                    }
                    'G' => col = step - 1,
                    'd' => row = step - 1,
                    'A' => row = row.saturating_sub(step),
                    'B' => row = row.saturating_add(step),
                    'C' => col = col.saturating_add(step),
                    'D' => col = col.saturating_sub(step),
                    'J' if first == 2 => cells = [[' '; COLUMNS]; ROWS],
                    'K' if row < ROWS && col < COLUMNS => cells[row][col..].fill(' '),
                    'b' if row < ROWS && col < COLUMNS => {
                        let end = col.saturating_add(step).min(COLUMNS);
                        cells[row][col..end].fill(previous);
                        col = end;
                    }
                    _ => {}
                }
            } else if ch == '\r' {
                col = 0;
            } else if ch == '\n' {
                row += 1;
            } else if row < ROWS && col < COLUMNS {
                if let Some(width) = ch.width().filter(|&width| width > 0) {
                    cells[row][col] = ch;
                    col += width;
                    previous = ch;
                }
            }
        }
        cells
            .iter()
            .map(|row| row.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[test]
fn renders_and_exports_without_terminal_graphics() {
    let binary = env::var_os("RATEQ_SMOKE_BINARY")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_rateq")))
        .canonicalize()
        .expect("locate the RaTeQ binary");
    for single in [false, true] {
        let fixture = Fixture::new();
        let mut terminal =
            Terminal::spawn(&binary, &fixture.0, single).expect("start RaTeQ in a PTY");
        terminal.expect("Warning 301: Preview graphics support is unconfirmed.");
        terminal.expect("Selected graphics protocol: unavailable");
        terminal.send(b"\r");
        terminal.expect("^F Find");
        terminal.send(b"\x06"); // Ctrl+F
        terminal.expect("Search:");
        terminal.send(b"missing\r");
        terminal.expect("No matches");
        terminal.send(b"\x18"); // Ctrl+X closes Find
        if single {
            terminal.expect("ENTER Preview");
            terminal.send(b"\r");
        }
        terminal.expect("This terminal does not support preview graphics.");
        if !single {
            terminal.send(b"\r");
        }
        terminal.expect("Current");

        for (key, name, signature) in [
            (b"p", "preview.png", b"\x89PNG\r\n\x1a\n".as_slice()),
            (b"s", "preview.svg", b"<svg".as_slice()),
        ] {
            terminal.send(b"\x05"); // Ctrl+E
            terminal.expect("Export preview as?");
            terminal.send(key);
            terminal.expect("File to write:");
            terminal.send(format!("\x15{name}\r").as_bytes()); // Ctrl+U, path, Enter
            terminal.expect("Wrote");
            let contents = fs::read(fixture.0.join(name)).unwrap();
            assert!(
                contents
                    .windows(signature.len())
                    .any(|bytes| bytes == signature),
                "{name} has an unexpected format"
            );
        }
        terminal.send(b"\x18"); // Ctrl+X
        terminal.expect_clean_exit();
    }
}
