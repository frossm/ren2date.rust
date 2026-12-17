use colored::Colorize;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn rename_file(source: &Path, new_name: &str, debug: bool, quiet: bool) -> io::Result<PathBuf> {
    if !source.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("File does not exist: {}", source.display()),
        ));
    }

    let destination = match source.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(new_name),
        _ => PathBuf::from(new_name),
    };

    if debug {
        println!(
            "{} '{}' -> '{}'",
            "DEBUG Rename:".bright_red(),
            source.display().to_string().bright_red(),
            destination.display().to_string().bright_red()
        );
    }

    fs::rename(source, &destination)?;

    if !quiet {
        println!(
            "{}: '{}' -> '{}'",
            "Renamed".bright_yellow(),
            source.display().to_string().bright_white(),
            destination.display().to_string().bright_white()
        );
    }

    Ok(destination)
}
