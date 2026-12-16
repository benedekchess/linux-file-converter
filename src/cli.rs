use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "fc",
    version,
    about = "Linux File Converter - Convert between various file formats",
    long_about = "A versatile CLI tool for converting images, markdown, and text encodings on Linux.\n\nExamples:\n  fc image input.png output.jpg\n  fc image input.png output.webp --format webp\n  fc markdown input.md output.html\n  fc markdown input.md output.pdf --to pdf\n  fc encoding input.txt output.txt --from latin1 --to utf-8"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short, long, global = true, help = "Enable verbose output")]
    pub verbose: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Convert image files between formats (PNG, JPEG, WEBP, GIF, BMP, TIFF, etc.)
    Image(ImageArgs),

    /// Convert Markdown to HTML or PDF
    Markdown(MarkdownArgs),

    /// Convert text file encodings (UTF-8, ASCII, Latin-1, UTF-16, etc.)
    Encoding(EncodingArgs),

    /// Generate shell completions
    Completions(CompletionsArgs),
}

#[derive(Parser, Debug)]
pub struct ImageArgs {
    /// Input image file
    #[arg(value_name = "INPUT")]
    pub input: PathBuf,

    /// Output image file
    #[arg(value_name = "OUTPUT")]
    pub output: PathBuf,

    /// Output format (auto-detected from output extension if not specified)
    #[arg(short, long, value_enum, help = "Output image format")]
    pub format: Option<ImageFormat>,

    /// JPEG quality (1-100, default: 90)
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=100), default_value = "90")]
    pub quality: u8,

    /// Preserve metadata (EXIF, etc.) where possible
    #[arg(long, default_value = "true")]
    pub preserve_metadata: bool,
}

#[derive(Parser, Debug)]
pub struct MarkdownArgs {
    /// Input Markdown file
    #[arg(value_name = "INPUT")]
    pub input: PathBuf,

    /// Output file (HTML or PDF)
    #[arg(value_name = "OUTPUT")]
    pub output: PathBuf,

    /// Output format
    #[arg(short, long, value_enum, default_value = "html")]
    pub to: MarkdownOutputFormat,

    /// Use GitHub-flavored markdown extensions
    #[arg(long, default_value = "true")]
    pub gfm: bool,

    /// Include table of contents in HTML output
    #[arg(long)]
    pub toc: bool,

    /// Custom CSS file for HTML output
    #[arg(long, value_name = "FILE")]
    pub css: Option<PathBuf>,
}

#[derive(Parser, Debug)]
pub struct EncodingArgs {
    /// Input text file
    #[arg(value_name = "INPUT")]
    pub input: Option<PathBuf>,

    /// Output text file
    #[arg(value_name = "OUTPUT")]
    pub output: Option<PathBuf>,

    /// Source encoding (required unless --list-encodings)
    #[arg(short, long, value_name = "ENCODING", help = "Source encoding (e.g., utf-8, latin1, ascii, utf-16le, windows-1252)", required_unless_present = "list_encodings")]
    pub from: Option<String>,

    /// Target encoding (required unless --list-encodings)
    #[arg(short, long, value_name = "ENCODING", help = "Target encoding (e.g., utf-8, latin1, ascii, utf-16le, windows-1252)", required_unless_present = "list_encodings")]
    pub to: Option<String>,

    /// List all supported encodings and exit
    #[arg(long)]
    pub list_encodings: bool,
}

#[derive(Parser, Debug)]
pub struct CompletionsArgs {
    /// Shell to generate completions for
    #[arg(value_enum)]
    pub shell: clap_complete::Shell,
}

#[derive(Copy, Clone, Debug, ValueEnum)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Webp,
    Gif,
    Bmp,
    Tiff,
    Ico,
    Tga,
    Pnm,
    Qoi,
}

impl ImageFormat {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "png" => Some(ImageFormat::Png),
            "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
            "webp" => Some(ImageFormat::Webp),
            "gif" => Some(ImageFormat::Gif),
            "bmp" => Some(ImageFormat::Bmp),
            "tiff" | "tif" => Some(ImageFormat::Tiff),
            "ico" => Some(ImageFormat::Ico),
            "tga" => Some(ImageFormat::Tga),
            "pnm" | "ppm" | "pgm" | "pbm" => Some(ImageFormat::Pnm),
            "qoi" => Some(ImageFormat::Qoi),
            _ => None,
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Webp => "webp",
            ImageFormat::Gif => "gif",
            ImageFormat::Bmp => "bmp",
            ImageFormat::Tiff => "tiff",
            ImageFormat::Ico => "ico",
            ImageFormat::Tga => "tga",
            ImageFormat::Pnm => "pnm",
            ImageFormat::Qoi => "qoi",
        }
    }

    pub fn mime_type(&self) -> &'static str {
        match self {
            ImageFormat::Png => "image/png",
            ImageFormat::Jpeg => "image/jpeg",
            ImageFormat::Webp => "image/webp",
            ImageFormat::Gif => "image/gif",
            ImageFormat::Bmp => "image/bmp",
            ImageFormat::Tiff => "image/tiff",
            ImageFormat::Ico => "image/vnd.microsoft.icon",
            ImageFormat::Tga => "image/x-tga",
            ImageFormat::Pnm => "image/x-portable-anymap",
            ImageFormat::Qoi => "image/qoi",
        }
    }
}

#[derive(Copy, Clone, Debug, ValueEnum)]
pub enum MarkdownOutputFormat {
    Html,
    Pdf,
}

impl MarkdownOutputFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            MarkdownOutputFormat::Html => "html",
            MarkdownOutputFormat::Pdf => "pdf",
        }
    }
}

#[derive(Copy, Clone, Debug, ValueEnum)]
pub enum SupportedEncoding {
    Utf8,
    Ascii,
    Latin1,
    Utf16Le,
    Utf16Be,
    Windows1252,
    Iso8859_2,
    Iso8859_5,
    Iso8859_7,
    Iso8859_10,
    Iso8859_13,
    Iso8859_15,
    Koi8R,
    Koi8U,
    MacRoman,
    Gbk,
    Big5,
    ShiftJis,
    EucJp,
    EucKr,
}

impl SupportedEncoding {
    pub fn all() -> &'static [SupportedEncoding] {
        &[
            SupportedEncoding::Utf8,
            SupportedEncoding::Ascii,
            SupportedEncoding::Latin1,
            SupportedEncoding::Utf16Le,
            SupportedEncoding::Utf16Be,
            SupportedEncoding::Windows1252,
            SupportedEncoding::Iso8859_2,
            SupportedEncoding::Iso8859_5,
            SupportedEncoding::Iso8859_7,
            SupportedEncoding::Iso8859_10,
            SupportedEncoding::Iso8859_13,
            SupportedEncoding::Iso8859_15,
            SupportedEncoding::Koi8R,
            SupportedEncoding::Koi8U,
            SupportedEncoding::MacRoman,
            SupportedEncoding::Gbk,
            SupportedEncoding::Big5,
            SupportedEncoding::ShiftJis,
            SupportedEncoding::EucJp,
            SupportedEncoding::EucKr,
        ]
    }

    pub fn encoding_rs_name(&self) -> &'static str {
        match self {
            SupportedEncoding::Utf8 => "utf-8",
            SupportedEncoding::Ascii => "ascii",
            SupportedEncoding::Latin1 => "windows-1252", // Latin1 maps to windows-1252 in encoding_rs
            SupportedEncoding::Utf16Le => "utf-16le",
            SupportedEncoding::Utf16Be => "utf-16be",
            SupportedEncoding::Windows1252 => "windows-1252",
            SupportedEncoding::Iso8859_2 => "iso-8859-2",
            SupportedEncoding::Iso8859_5 => "iso-8859-5",
            SupportedEncoding::Iso8859_7 => "iso-8859-7",
            SupportedEncoding::Iso8859_10 => "iso-8859-10",
            SupportedEncoding::Iso8859_13 => "iso-8859-13",
            SupportedEncoding::Iso8859_15 => "iso-8859-15",
            SupportedEncoding::Koi8R => "koi8-r",
            SupportedEncoding::Koi8U => "koi8-u",
            SupportedEncoding::MacRoman => "macintosh",
            SupportedEncoding::Gbk => "gbk",
            SupportedEncoding::Big5 => "big5",
            SupportedEncoding::ShiftJis => "shift_jis",
            SupportedEncoding::EucJp => "euc-jp",
            SupportedEncoding::EucKr => "euc-kr",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        let s = s.to_lowercase().replace('-', "").replace('_', "");
        match s.as_str() {
            "utf8" | "utf-8" => Some(SupportedEncoding::Utf8),
            "ascii" => Some(SupportedEncoding::Ascii),
            "latin1" | "latin-1" | "iso88591" | "iso-8859-1" => Some(SupportedEncoding::Latin1),
            "utf16le" | "utf-16le" => Some(SupportedEncoding::Utf16Le),
            "utf16be" | "utf-16be" => Some(SupportedEncoding::Utf16Be),
            "windows1252" | "cp1252" => Some(SupportedEncoding::Windows1252),
            "iso88592" | "iso-8859-2" => Some(SupportedEncoding::Iso8859_2),
            "iso88595" | "iso-8859-5" => Some(SupportedEncoding::Iso8859_5),
            "iso88597" | "iso-8859-7" => Some(SupportedEncoding::Iso8859_7),
            "iso885910" | "iso-8859-10" => Some(SupportedEncoding::Iso8859_10),
            "iso885913" | "iso-8859-13" => Some(SupportedEncoding::Iso8859_13),
            "iso885915" | "iso-8859-15" => Some(SupportedEncoding::Iso8859_15),
            "koi8r" | "koi8-r" => Some(SupportedEncoding::Koi8R),
            "koi8u" | "koi8-u" => Some(SupportedEncoding::Koi8U),
            "macroman" | "mac-roman" => Some(SupportedEncoding::MacRoman),
            "gbk" | "cp936" => Some(SupportedEncoding::Gbk),
            "big5" | "cp950" => Some(SupportedEncoding::Big5),
            "shiftjis" | "shift-jis" | "sjis" => Some(SupportedEncoding::ShiftJis),
            "eucjp" | "euc-jp" => Some(SupportedEncoding::EucJp),
            "euckr" | "euc-kr" => Some(SupportedEncoding::EucKr),
            _ => None,
        }
    }
}