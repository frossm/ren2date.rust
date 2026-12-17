/*
 ******************************************************************************************
 * Ren2date
 * 
 * Ren2Date will rename one or more files to a timestap based name
 ******************************************************************************************/

// Modules
mod github;
mod rename;
mod template;

// Imports
use chrono::{Datelike, Local};
use clap::{ArgAction, Parser};
use clap::builder::styling::{AnsiColor, Effects, Styles};
use colored::Colorize;
use std::path::PathBuf;
use template::Template;

// Constants
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

// -------------------------------------------------------------------------------
// help_styles(): Define the style of the help display
//   Header: Section titles like Arguments: and Options:.
//   Usage: The Usage: ... line showing how to call the command
//   Literal: Exact keywords or flags you type as-is, such as -p, --preset, -c, or --custom
// -------------------------------------------------------------------------------
fn help_styles() -> Styles {
    Styles::styled()
        .header(AnsiColor::White.on_default() | Effects::BOLD)
        .usage(AnsiColor::White.on_default() | Effects::BOLD)
        .literal(AnsiColor::Cyan.on_default() | Effects::BOLD)
        // `clap` uses `context` for description / context text in help output
        .context(AnsiColor::White.on_default())
}

// -------------------------------------------------------------------------------
// Define command line argument parser
// -------------------------------------------------------------------------------
/// Ren2Date will rename one or more files to a timestap based name
#[derive(Parser, Debug)]
#[command(
    name = "ren2date",
    version,
    about = "Ren2Date will rename one or more files to a timestap based name",
    styles = help_styles(),
    disable_help_flag = true)]
struct Cli {
    /// Select the style from the predefined templates (00-17)
    #[arg(
        short = 'p',
        long = "preset",
        value_parser = clap::value_parser!(u8).range(0..=17),
        long_help = concat!(
            "Select the style from predefined templates (00-17)\n",
            "\n",
            "Predefined Styles:\n",
            "  00 - YYYY-MM-DD_filename.ext     01 - YYYY-MM-DD-filename.ext\n",
            "  02 - YYYY_MM_DD_filename.ext     03 - YYYYMMDD-filename.ext\n",
            "  04 - YYYYMMDD_filename.ext       05 - MM-DD-YYYY-filename.ext\n",
            "  06 - MM_DD_YYYY_filename.ext     07 - MMDDYYYY-filename.ext\n",
            "  08 - MMDDYYYY-filename.ext       09 - filename-YYYY-MM-DD.ext\n",
            "  10 - filename_YYYY_MM_DD.ext     11 - filenameYYYYMMDD.ext\n",
            "  12 - filenameYYYYMMDD.ext        13 - filename-MM-DD-YYYY.ext\n",
            "  14 - filename_MM_DD_YYYY.ext     15 - filename-MMDDYYYY.ext\n",
            "  16 - filename_MMDDYYYY.ext       17 - YYYY-MM-DD_HH-MM-SS_filename.ext\n",
        )
    )]
    preset: Option<u8>,

    /// Custom style with case-sensitive placeholders (YYYY, MM, DD, HH, NN, SS)
    #[arg(
        short = 'c',
        long = "custom",
        long_help = concat!(
            "You may include a string with placeholders.  These will be replaced when renaming\n",
            "Please note that the placeholders are case sensitive\n",
            "\n",
            "  YYYY - Current Year            MM - Current Month Number\n",
            "  DD   - Current Day Number      HH - Current Hour\n",
            "  NN   - Current Minute          SS - Current Seconds\n",
            "  FILENAME - Name of the File    EXT- Filename's Extension",
        )
    )]
    custom_style: Option<String>,

    /// Start in debug mode
    #[arg(
        short = 'D',
        long = "debug",
        long_help = "Start in debug mode",
        action = ArgAction::SetTrue
    )]
    debug: bool,

    /// Quiet mode: Only errors / failures will be displayed
    #[arg(
        short = 'q',
        long = "quiet",
        long_help = "Quiet mode: Only errors / failures will be displayed",
        action = ArgAction::SetTrue
    )]
    quiet: bool,

   /// Print full help information
   #[arg(
        short = 'h', 
	    long = "help", 
	    action = ArgAction::HelpLong
	)]
    help: Option<bool>,

    /// Display the program version and latest GitHub release
    #[arg(
        short = 'v',
        long = "version-info",
        long_help = "Display the program version and latest GitHub release",
        action = ArgAction::SetTrue
    )]
    version_info: bool,

    /// Files to rename with the timestamp
    #[arg(value_name = "FILENAME", required_unless_present = "version_info")]
    files: Vec<PathBuf>,
}

// -------------------------------------------------------------------------------
/// display_version(): Display the program version and latest GitHub release
// -------------------------------------------------------------------------------
fn display_version(debug: bool) {
    let latest = github::update_check("ren2date.rust", debug);

    println!(
        "{}       {}{}",
        "Ren2Date version:".bright_white(),
        "v".bright_yellow(),
        APP_VERSION.bright_yellow()
    );

    println!(
        "{}  {}",
        "Latest GitHub release:".bright_white(),
        latest.bright_yellow()
    );

    println!(
        "{}      {}",
        "Ren2Date HomePage:".bright_white(),
        env!("CARGO_PKG_REPOSITORY").bright_yellow()
    );

    println!("\n{}", copyright_notice().bright_cyan());
}

// -------------------------------------------------------------------------------
/// copyright_notice(): Generate the copyright notice
// -------------------------------------------------------------------------------
fn copyright_notice() -> String {
    format!(
        "Copyright 2004-{} by {}. All rights reserved.",
        Local::now().year(),
        env!("CARGO_PKG_AUTHORS")
    )
}

// -------------------------------------------------------------------------------
/// Main(): Program entry point
// -------------------------------------------------------------------------------
fn main() {
    let args = Cli::parse();

    // Display current version & latest GitHub release - then exit
    if args.version_info {
        display_version(args.debug);
        return;
    }

    // If we're in debug mode, display the parsed arguments
	if args.debug {
        println!("DEBUG parsed args: {args:#?}");
    }

    // Resolve preset or custom template once before processing files
    let preset_code = args.preset.map(|p| format!("{p:02}"));
    let tmpl = Template::resolve(
        preset_code.as_deref(),
        args.custom_style.as_deref(),
        args.debug,
    );

    // Display CLI values and other debug information
    if args.debug {
        println!("DEBUG resolved pattern: {}", tmpl.pattern());
        println!("Preset: {:?}", args.preset);
        println!("Custom: {:?}", args.custom_style);
        println!("Quiet: {}", args.quiet);
        println!("Files: {} item(s)", args.files.len());
    }

    // Loop through the files provided on the command line and rename them
    for file in args.files {
        let stem = match file.file_stem().and_then(|s| s.to_str()) {
            Some(s) if !s.is_empty() => s,
            _ => {
                eprintln!("Invalid file name for {:?}", file);
                continue;
            }
        };

        let extension = file.extension().and_then(|e| e.to_str()).unwrap_or("");
        let target_name = tmpl.apply_tokens(stem, extension);

        if let Err(err) = rename::rename_file(&file, &target_name, args.debug, args.quiet) {
            eprintln!("Failed to rename {:?}: {err}", file);
        }
    }
}
