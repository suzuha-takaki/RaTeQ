mod cli;
mod files;
mod graphics;
mod persistence;
mod render;
mod setup;
mod ui;

use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};

fn decode(bytes: Vec<u8>) -> Result<String, String> {
    if bytes.contains(&0) {
        return Err("Error 406: Source file contains a NUL byte. Use a UTF-8 text file.".into());
    }
    let text = String::from_utf8(bytes)
        .map_err(|_| "Error 406: Source file contains invalid UTF-8.".to_owned())?;
    Ok(text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned())
}
fn load(path: &Path) -> Result<String, String> {
    match fs::read(path) {
        Ok(bytes) => decode(bytes),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("Error 501: Could not open {}: {e}", path.display())),
    }
}
fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Internal subprocess keeps expensive rendering cancellable without blocking input.
    if args.first().is_some_and(|a| a == "--internal-render") {
        let width = args
            .get(1)
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|&w| w > 0);
        let mut source = String::new();
        io::stdin()
            .read_to_string(&mut source)
            .map_err(|e| e.to_string())?;
        io::stdout()
            .write_all(&render::png(&source, width)?)
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    match cli::parse(&args)? {
        cli::Command::Help => println!("{}", cli::HELP),
        cli::Command::Version => println!("rateq {}", env!("CARGO_PKG_VERSION")),
        cli::Command::Run(mut options) => {
            let mut startup_message = None;
            let locations = match persistence::Locations::from_environment() {
                Ok(locations) => Some(locations),
                Err(e) if options.resume => {
                    return Err(format!(
                        "Error 503: Could not locate persistence configuration: {e}"
                    ))
                }
                Err(_) => None,
            };
            let mut store = match locations
                .as_ref()
                .map(persistence::Locations::discover)
                .transpose()
            {
                Ok(store) => store.flatten(),
                Err(e) if options.resume => {
                    return Err(format!(
                        "Error 503: Could not read persistence configuration: {e}"
                    ))
                }
                Err(e) => {
                    startup_message =
                        Some(format!("Warning 502: Persistence is unavailable for this session: {e}"));
                    None
                }
            };
            if options.resume && store.is_none() {
                let locations = locations
                    .as_ref()
                    .expect("resume requires known application locations");
                match setup::run(locations).map_err(|e| e.to_string())? {
                    setup::Outcome::Enabled(enabled) => store = Some(enabled),
                    setup::Outcome::Continue => {
                        options.resume = false;
                        startup_message =
                            Some("Resume was skipped; persistence is not enabled.".into());
                    }
                    setup::Outcome::Cancel => return Ok(()),
                }
            }
            let source = if options.resume {
                let source_path = store
                    .as_ref()
                    .expect("resume requires enabled persistence")
                    .last_source()
                    .map_err(|e| format!("Error 505: Could not read resume history: {e}"))?
                    .ok_or("Error 408: No saved source to resume.\nSave a source in a regular session to establish resume history.")?;
                let bytes = fs::read(&source_path).map_err(|e| {
                    format!("Error 506: Could not reopen {}: {e}", source_path.display())
                })?;
                let source = decode(bytes)?;
                options.file = Some(source_path);
                source
            } else {
                options
                    .file
                    .as_deref()
                    .map(load)
                    .transpose()?
                    .unwrap_or_default()
            };
            ui::run(options, source, store, startup_message).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opens_bom_and_rejects_binary() {
        let p = std::env::temp_dir().join(format!("rateq-load-test-{}", std::process::id()));
        fs::write(&p, b"\xef\xbb\xbfx").unwrap();
        assert_eq!(load(&p).unwrap(), "x");
        fs::write(&p, b"a\0b").unwrap();
        assert!(load(&p).unwrap_err().starts_with("Error 406:"));
        fs::write(&p, b"\xff").unwrap();
        assert!(load(&p).unwrap_err().starts_with("Error 406:"));
        fs::remove_file(&p).unwrap();
        assert!(load(&p).unwrap().is_empty());
        assert!(load(p.parent().unwrap()).unwrap_err().starts_with("Error 501:"));
    }
}
