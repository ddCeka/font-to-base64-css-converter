use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::path::Path;

pub struct FontFile {
    pub name: String,
    pub data: Vec<u8>,
}

pub enum CssStyleOption {
    /// Emits Obsidian's built-in `:root` font variables.
    Default,
    Custom {
        class_name: String,
    },
    Force,
    None,
}

pub fn filter_valid_fonts(files: Vec<FontFile>) -> Result<Vec<FontFile>, &'static str> {
    let valid_extensions = ["woff", "ttf", "woff2", "otf"];

    let valid_files: Vec<FontFile> = files
        .into_iter()
        .filter(|file| {
            Path::new(&file.name)
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| valid_extensions.contains(&ext.to_lowercase().as_str()))
        })
        .collect();

    if valid_files.is_empty() {
        Err("Please select valid font files (.woff, .ttf, .woff2, .otf)")
    } else {
        Ok(valid_files)
    }
}

#[must_use]
pub fn get_font_mime_type(extension: &str) -> &'static str {
    match extension.to_lowercase().as_str() {
        "woff" => "font/woff",
        "ttf" => "font/truetype",
        "woff2" => "font/woff2",
        "otf" => "font/opentype",
        _ => "font",
    }
}

fn get_font_family_name(filename: &str) -> String {
    // Split on first dot instead of `file_stem()` to match original JS `split('.')[0]` behavior on multi-dot names.
    filename
        .split('.')
        .next()
        .unwrap_or("custom-font")
        .to_lowercase()
}

#[must_use]
pub fn convert_single_font(file: &FontFile) -> String {
    let base64_data = STANDARD.encode(&file.data);
    let font_family = get_font_family_name(&file.name);

    let extension = Path::new(&file.name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("");

    let mime_type = get_font_mime_type(extension);

    format!(
        "@font-face {{\n    font-family: '{font_family}';\n    src: url(data:{mime_type};base64,{base64_data});\n}}"
    )
}

pub fn convert_fonts(
    files: &[FontFile],
    style_option: CssStyleOption,
) -> Result<String, &'static str> {
    let mut blocks: Vec<String> = files.iter().map(convert_single_font).collect();

    let font_families: Vec<String> = files
        .iter()
        .map(|f| get_font_family_name(&f.name))
        .collect();

    let styling_css = generate_styling_css(&font_families, style_option)?;
    if !styling_css.is_empty() {
        blocks.push(styling_css);
    }

    Ok(blocks.join("\n\n"))
}

fn generate_styling_css(
    font_families: &[String],
    style_option: CssStyleOption,
) -> Result<String, &'static str> {
    // Only auto-bind the font name when unambiguous; multiple fonts require manual selection.
    let single_font = if font_families.len() == 1 {
        Some(font_families[0].as_str())
    } else {
        None
    };

    match style_option {
        CssStyleOption::Default => Ok(match single_font {
            Some(name) => format!(
                ":root {{\n    \
                --font-default: '{name}';\n    \
                --default-font: '{name}';\n    \
                --font-family-editor: '{name}';\n    \
                --font-monospace-default: '{name}';\n    \
                --font-interface-override: '{name}';\n    \
                --font-text-override: '{name}';\n    \
                --font-monospace-override: '{name}';\n\
                }}"
            ),
            None => format!(
                "/* Default Obsidian CSS Variables */\n\
                /* Replace 'your-font-name' with one of: {} */\n\
                :root {{\n    \
                --font-default: 'your-font-name';\n    \
                --default-font: 'your-font-name';\n    \
                --font-family-editor: 'your-font-name';\n    \
                --font-monospace-default: 'your-font-name';\n    \
                --font-interface-override: 'your-font-name';\n    \
                --font-text-override: 'your-font-name';\n    \
                --font-monospace-override: 'your-font-name';\n\
                }}",
                font_families.join(", ")
            ),
        }),

        CssStyleOption::Custom { class_name } => {
            let trimmed = class_name.trim();
            if trimmed.is_empty() {
                return Err("Please enter a custom CSS class name");
            }
            Ok(match single_font {
                Some(name) => format!("{trimmed} {{\n    font-family: '{name}' !important;\n}}"),
                None => format!(
                    "/* Custom CSS Class */\n\
                    /* Replace 'your-font-name' with one of: {} */\n\
                    {trimmed} {{\n    font-family: 'your-font-name' !important;\n}}",
                    font_families.join(", ")
                ),
            })
        }

        CssStyleOption::Force => Ok(match single_font {
            Some(name) => format!(
                "/* Force style for all elements */\n* {{\n    font-family: '{name}' !important;\n}}"
            ),
            None => format!(
                "/* Force style for all elements */\n\
                /* Replace 'your-font-name' with one of: {} */\n\
                * {{\n    font-family: 'your-font-name' !important;\n}}",
                font_families.join(", ")
            ),
        }),

        CssStyleOption::None => Ok(String::new()),
    }
}
