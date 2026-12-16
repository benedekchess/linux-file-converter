# Linux File Converter (fc)

A versatile CLI tool for converting between various file formats on Linux. Supports images, Markdown, and text encodings.

## Features

- **Image Conversion**: Convert between PNG, JPEG, WEBP, GIF, BMP, TIFF, ICO, TGA, PNM, QOI
- **Markdown Conversion**: Convert Markdown to HTML or PDF (requires `wkhtmltopdf`)
- **Text Encoding Conversion**: Convert between UTF-8, ASCII, Latin-1, UTF-16, Windows-1252, and many more

## Installation

### From Source

```bash
git clone https://github.com/benedek/linux-file-converter
cd linux-file-converter
cargo build --release
sudo cp target/release/linux-file-converter /usr/local/bin/fc
```

Or install directly with cargo:

```bash
cargo install --git https://github.com/benedek/linux-file-converter
```

### Binary Release

Download the latest release from [GitHub Releases](https://github.com/benedek/linux-file-converter/releases).

## Usage

```bash
# Image conversion
fc image input.png output.jpg
fc image input.png output.webp --format webp
fc image input.png output.jpg --quality 80

# Markdown conversion
fc markdown input.md output.html
fc markdown input.md output.html --toc
fc markdown input.md output.pdf --to pdf

# Text encoding conversion
fc encoding input.txt output.txt --from utf-8 --to latin1
fc encoding input.txt output.txt --from windows-1252 --to utf-8
fc encoding --list-encodings

# Shell completions
fc completions bash > /etc/bash_completion.d/fc
fc completions zsh > ~/.zsh/completions/_fc
fc completions fish > ~/.config/fish/completions/fc.fish
```

## Commands

### `fc image`

Convert image files between formats.

```
fc image <INPUT> <OUTPUT> [OPTIONS]

Options:
  --format <FORMAT>     Output format (auto-detected from extension if not specified)
  --quality <1-100>     JPEG quality (default: 90)
  --preserve-metadata   Preserve EXIF/metadata (default: true)
```

Supported formats: `png`, `jpeg`, `jpg`, `webp`, `gif`, `bmp`, `tiff`, `tif`, `ico`, `tga`, `pnm`, `ppm`, `pgm`, `pbm`, `qoi`

### `fc markdown`

Convert Markdown to HTML or PDF.

```
fc markdown <INPUT> <OUTPUT> [OPTIONS]

Options:
  --to <FORMAT>         Output format: html (default) or pdf
  --gfm / --no-gfm      Enable/disable GitHub-flavored markdown (default: enabled)
  --toc                 Include table of contents in HTML output
  --css <FILE>          Custom CSS file for HTML output
```

**Note**: PDF conversion requires `wkhtmltopdf` to be installed:
- Ubuntu/Debian: `sudo apt install wkhtmltopdf`
- Fedora: `sudo dnf install wkhtmltopdf`
- macOS: `brew install wkhtmltopdf`

### `fc encoding`

Convert text file encodings.

```
fc encoding <INPUT> <OUTPUT> --from <ENCODING> --to <ENCODING>
fc encoding --list-encodings
```

Supported encodings: `utf-8`, `ascii`, `latin1`, `utf-16le`, `utf-16be`, `windows-1252`, `iso-8859-2`, `iso-8859-5`, `iso-8859-7`, `iso-8859-10`, `iso-8859-13`, `iso-8859-15`, `koi8-r`, `koi8-u`, `macroman`, `gbk`, `big5`, `shift_jis`, `euc-jp`, `euc-kr`

## Examples

```bash
# Convert PNG to JPEG with high quality
fc image photo.png photo.jpg --quality 95

# Convert PNG to WEBP (auto-detected from extension)
fc image photo.png photo.webp

# Convert Markdown to HTML with table of contents
fc markdown README.md README.html --toc

# Convert Markdown to PDF
fc markdown document.md document.pdf --to pdf

# Convert legacy Latin-1 file to UTF-8
fc encoding legacy.txt modern.txt --from latin1 --to utf-8

# Convert Windows-1252 to UTF-8
fc encoding windows.txt unix.txt --from windows-1252 --to utf-8

# See all supported encodings
fc encoding --list-encodings
```

## Building from Source

Requires Rust 1.70+.

```bash
git clone https://github.com/benedek/linux-file-converter
cd linux-file-converter
cargo build --release
```

The binary will be at `target/release/linux-file-converter`.

## License

MIT License - see [LICENSE](LICENSE) for details.

## Contributing

Contributions welcome! Please open an issue or PR.