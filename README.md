# Font to Base64 CSS Converter (CLI)

A fast, offline command-line tool written in Rust that converts font files (`.woff`, `.ttf`, `.woff2`, `.otf`) into Base64-encoded CSS snippets for Obsidian. This tool ports the core font conversion logic from the Obsidian Custom Font Plugin into a lightweight CLI utility.

## Features

- **Multiple Font Format Support**: Converts `.woff`, `.ttf`, `.woff2`, and `.otf` files with proper MIME types (`font/woff`, `font/truetype`, `font/woff2`, `font/opentype`).
- **Batch & Directory Processing**: Accepts single files, multiple files, or directories (non-recursive) in a single command.
- **Flexible CSS Styling Modes**:
  - `default`: Generates Obsidian's built-in `:root` CSS variables (`--font-default`, `--font-family-editor`, `--font-monospace-default`, etc.).
  - `custom`: Scopes the font family to a custom CSS selector with `!important`.
  - `force`: Applies the font globally across all elements (`* { font-family: ... !important; }`).
  - `none`: Outputs raw `@font-face` declarations only.
- **Smart Output Placement**: Automatically saves `<font-name>-font.css` (for single fonts) or `custom-fonts.css` (for multiple fonts) alongside your input files, or writes directly to a custom path or `stdout`.
- **100% Offline & Private**: Processes everything locally on your machine with zero network requests.

## Installation

Make sure you have [Rust and Cargo](https://rustup.rs) installed, then build from source:

```bash
git clone https://github.com/ddCeka/font-to-base64-css-converter.git
cd font-to-base64-css-converter
cargo install --path .
```

## Usage

```bash
font-converter [OPTIONS] <INPUTS>...
```

### Examples

**Convert a single font (outputs `inter-font.css` beside the input):**
```bash
font-converter Inter.woff2
```

**Convert multiple fonts or an entire folder (outputs `custom-fonts.css`):**
```bash
font-converter ./fonts/
font-converter Inter.woff2 FiraCode.ttf
```

**Target a specific CSS class:**
```bash
font-converter Inter.woff2 --style custom --class-name ".markdown-preview-view"
```

**Force the font globally and specify a custom output path:**
```bash
font-converter Inter.woff2 --style force --output ~/.obsidian/snippets/custom-font.css
```

**Output raw `@font-face` rules directly to `stdout`:**
```bash
font-converter Inter.woff2 --style none --stdout
```

### CLI Options

| Flag / Argument | Description | Default |
| :--- | :--- | :--- |
| `<INPUTS>...` | One or more font files or directories containing fonts. | *Required* |
| `-o, --output <PATH>` | Custom output file path (conflicts with `--stdout`). | Beside input or `./` |
| `--stdout` | Print generated CSS to standard output instead of writing a file. | `false` |
| `-s, --style <MODE>` | CSS wrapper style: `default`, `custom`, `force`, or `none`. | `default` |
| `-c, --class-name <NAME>` | CSS selector to use when `--style custom` is selected. | *None* |
| `-h, --help` | Print help information. | — |
| `-V, --version` | Print version information. | — |

## For Obsidian Users

1. Generate your CSS file directly into your vault's `.obsidian/snippets/` directory (or move the generated `.css` file there).
2. Open Obsidian and go to **Settings → Appearance → CSS snippets**.
3. Click the reload icon if needed, then toggle your new font snippet **On**.

> **Note for Multi-Font Batches:** When converting multiple fonts at once with `default`, `custom`, or `force` styles, the generated CSS uses `'your-font-name'` as a placeholder and lists all available font family names in a comment at the top so you can assign them as needed.

## Library Usage

This crate also exposes its core conversion functions (`filter_valid_fonts`, `convert_single_font`, `convert_fonts`, `default_output_filename`) if you want to integrate font-to-Base64 CSS generation into your own Rust project.

## License

[MIT](LICENSE)
