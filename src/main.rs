use clap::{Parser, ValueEnum};
use font_converter::{
    CssStyleOption, FontFile, convert_fonts, default_output_filename, filter_valid_fonts,
};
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

    /// Custom output path; defaults to placing the CSS beside the input or in pwd if paths span multiple folders.
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Print generated CSS to stdout instead of writing a file.
    #[arg(long, conflicts_with = "output")]
    stdout: bool,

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

    if cli.stdout {
        println!("{css}");
        return;
    }

    let out_path = cli
        .output
        .unwrap_or_else(|| resolve_output_path(&cli.inputs, &valid_fonts));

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

fn resolve_output_path(inputs: &[PathBuf], valid_fonts: &[FontFile]) -> PathBuf {
    let filename = default_output_filename(valid_fonts);

    let mut dirs = inputs.iter().map(|p| {
        if p.is_dir() {
            p.as_path()
        } else {
            // `parent()` is `Some("")` for bare filenames like `Inter.woff2`, which joins cleanly as a relative path.
            p.parent().unwrap_or_else(|| Path::new(""))
        }
    });

    if let Some(first_dir) = dirs.next()
        && dirs.all(|d| d == first_dir)
    {
        return first_dir.join(filename);
    }

    // Multiple inputs from different folders fall back to pwd to avoid picking an arbitrary folder.
    PathBuf::from(filename)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_font(name: &str) -> FontFile {
        FontFile {
            name: name.to_owned(),
            data: Vec::new(),
        }
    }

    #[test]
    fn resolves_beside_single_input_file() {
        let inputs = vec![PathBuf::from("assets/fonts/Inter.woff2")];
        let fonts = vec![sample_font("Inter.woff2")];

        assert_eq!(
            resolve_output_path(&inputs, &fonts),
            PathBuf::from("assets/fonts/inter-font.css")
        );
    }

    #[test]
    fn resolves_inside_shared_parent_directory() {
        let inputs = vec![
            PathBuf::from("assets/fonts/Inter.woff2"),
            PathBuf::from("assets/fonts/Roboto.ttf"),
        ];
        let fonts = vec![sample_font("Inter.woff2"), sample_font("Roboto.ttf")];

        assert_eq!(
            resolve_output_path(&inputs, &fonts),
            PathBuf::from("assets/fonts/custom-fonts.css")
        );
    }

    #[test]
    fn falls_back_to_pwd_when_inputs_span_multiple_folders() {
        let inputs = vec![
            PathBuf::from("folder_a/Inter.woff2"),
            PathBuf::from("folder_b/Roboto.ttf"),
        ];
        let fonts = vec![sample_font("Inter.woff2"), sample_font("Roboto.ttf")];

        assert_eq!(
            resolve_output_path(&inputs, &fonts),
            PathBuf::from("custom-fonts.css")
        );
    }
}
