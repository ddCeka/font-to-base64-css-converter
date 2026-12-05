use clap::{Parser, ValueEnum};
use font_converter::{CssStyleOption, FontFile, convert_fonts, filter_valid_fonts};
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

#[derive(Parser)]
#[command(
    name = "font-converter",
    version,
    about = "Convert font files (.woff, .ttf, .woff2, .otf) into Base64-encoded Obsidian CSS"
)]
struct Cli {
    #[arg(required = true)]
    inputs: Vec<PathBuf>,

    /// Writes to stdout when omitted so output can be piped directly to clipboards or files.
    #[arg(short, long)]
    output: Option<PathBuf>,

    #[arg(short, long, value_enum, default_value_t = StyleMode::Default)]
    style: StyleMode,

    #[arg(short, long)]
    class_name: Option<String>,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
enum StyleMode {
    Default,
    Custom,
    Force,
    None,
}

fn main() {
    let cli = Cli::parse();

    let style_option = match cli.style {
        StyleMode::Default => CssStyleOption::Default,
        StyleMode::Force => CssStyleOption::Force,
        StyleMode::None => CssStyleOption::None,
        StyleMode::Custom => match cli.class_name {
            Some(name) => CssStyleOption::Custom { class_name: name },
            None => {
                eprintln!("Error: --class-name is required when using --style custom");
                process::exit(1);
            }
        },
    };

    let loaded_files = collect_files(&cli.inputs);

    let valid_fonts = match filter_valid_fonts(loaded_files) {
        Ok(fonts) => fonts,
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    };

    let css = match convert_fonts(&valid_fonts, style_option) {
        Ok(output) => output,
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    };

    match cli.output {
        Some(out_path) => {
            if let Err(err) = fs::write(&out_path, &css) {
                eprintln!("Failed to write '{}': {err}", out_path.display());
                process::exit(1);
            }
            println!(
                "Converted {} font(s) -> {}",
                valid_fonts.len(),
                out_path.display()
            );
        }
        None => println!("{css}"),
    }
}

fn collect_files(paths: &[PathBuf]) -> Vec<FontFile> {
    let mut files = Vec::new();

    for path in paths {
        if path.is_dir() {
            // Non-recursive: avoids pulling in unrelated fonts from nested subdirectories.
            match fs::read_dir(path) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        let entry_path = entry.path();
                        if entry_path.is_file()
                            && let Some(font) = read_single_file(&entry_path)
                        {
                            files.push(font);
                        }
                    }
                }
                Err(err) => eprintln!(
                    "Warning: could not read directory '{}': {err}",
                    path.display()
                ),
            }
        } else if path.is_file()
            && let Some(font) = read_single_file(path)
        {
            files.push(font);
        } else if !path.exists() {
            eprintln!("Warning: '{}' does not exist, skipping", path.display());
        }
    }

    files
}

fn read_single_file(path: &Path) -> Option<FontFile> {
    let name = path.file_name()?.to_string_lossy().into_owned();
    match fs::read(path) {
        Ok(data) => Some(FontFile { name, data }),
        Err(err) => {
            eprintln!("Warning: failed to read '{}': {err}", path.display());
            None
        }
    }
}
