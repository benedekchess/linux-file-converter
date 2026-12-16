use crate::cli::MarkdownOutputFormat;
use crate::error::Result;
use pulldown_cmark::{html, Options, Parser, Event, Tag, TagEnd};
use std::fs;
use std::path::Path;
use std::process::Command;

pub struct MarkdownConverter {
    pub output_format: MarkdownOutputFormat,
    pub gfm: bool,
    pub toc: bool,
    pub css: Option<String>,
}

impl MarkdownConverter {
    pub fn new(
        output_format: MarkdownOutputFormat,
        gfm: bool,
        toc: bool,
        css: Option<String>,
    ) -> Self {
        Self {
            output_format,
            gfm,
            toc,
            css,
        }
    }

    fn parse_options(&self) -> Options {
        let mut opts = Options::empty();
        if self.gfm {
            opts |= Options::ENABLE_STRIKETHROUGH;
            opts |= Options::ENABLE_TABLES;
            opts |= Options::ENABLE_TASKLISTS;
            opts |= Options::ENABLE_FOOTNOTES;
            opts |= Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
        }
        opts
    }

    fn markdown_to_html(&self, markdown: &str) -> String {
        let parser = Parser::new_ext(markdown, self.parse_options());

        let mut html_output = String::new();
        html::push_html(&mut html_output, parser);

        if self.toc {
            html_output = self.add_toc(&html_output);
        }

        self.wrap_html(&html_output)
    }

    fn add_toc(&self, html: &str) -> String {
        let mut toc = String::from("<nav id=\"table-of-contents\"><h2>Table of Contents</h2><ul>");
        let mut in_heading = false;
        let mut heading_level = 0;
        let mut heading_text = String::new();
        let mut heading_id = 0;

        for event in Parser::new_ext(html, Options::empty()) {
            match event {
                Event::Start(Tag::Heading { level, .. }) => {
                    in_heading = true;
                    heading_level = level as usize;
                    heading_text.clear();
                }
                Event::Text(text) if in_heading => {
                    heading_text.push_str(&text);
                }
                Event::End(TagEnd::Heading(_)) if in_heading => {
                    in_heading = false;
                    let id = format!("heading-{}", heading_id);
                    heading_id += 1;
                    let indent = "  ".repeat(heading_level.saturating_sub(1));
                    toc.push_str(&format!(
                        "{}<li><a href=\"#{}\">{}</a></li>",
                        indent, id, heading_text
                    ));
                }
                _ => {}
            }
        }
        toc.push_str("</ul></nav>\n");
        toc + html
    }

    fn wrap_html(&self, body: &str) -> String {
        let css_link = self.css.as_ref().map(|c| format!("<link rel=\"stylesheet\" href=\"{}\">", c)).unwrap_or_default();
        let default_css = if self.css.is_none() {
            r#"<style>
                body { font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; line-height: 1.6; max-width: 900px; margin: 0 auto; padding: 2rem; }
                code { background: #f4f4f4; padding: 0.2em 0.4em; border-radius: 3px; }
                pre { background: #f4f4f4; padding: 1rem; border-radius: 5px; overflow-x: auto; }
                pre code { background: none; padding: 0; }
                table { border-collapse: collapse; width: 100%; }
                th, td { border: 1px solid #ddd; padding: 0.5rem; text-align: left; }
                th { background: #f4f4f4; }
                blockquote { border-left: 4px solid #ddd; margin: 0; padding-left: 1rem; color: #666; }
                #table-of-contents { border: 1px solid #ddd; padding: 1rem; margin-bottom: 2rem; border-radius: 5px; }
                #table-of-contents ul { list-style: none; padding-left: 1.5rem; }
                #table-of-contents a { text-decoration: none; color: #333; }
                #table-of-contents a:hover { text-decoration: underline; }
            </style>"#
        } else {
            ""
        };

        format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Converted Markdown</title>
    {}
    {}
</head>
<body>
{}
</body>
</html>"#,
            css_link, default_css, body
        )
    }

    fn html_to_pdf(&self, html: &str, output_path: &Path) -> Result<()> {
        let temp_html = output_path.with_extension("html");
        fs::write(&temp_html, html)?;

        let status = Command::new("wkhtmltopdf")
            .arg("--enable-local-file-access")
            .arg(&temp_html)
            .arg(output_path)
            .status()
            .map_err(|_| crate::error::ConversionError::MissingDependency(
                "wkhtmltopdf not found. Install it with: sudo apt install wkhtmltopdf (Ubuntu/Debian) or sudo dnf install wkhtmltopdf (Fedora) or brew install wkhtmltopdf (macOS)".to_string()
            ))?;

        let _ = fs::remove_file(&temp_html);

        if !status.success() {
            return Err(crate::error::ConversionError::Markdown(
                "wkhtmltopdf failed to convert HTML to PDF".to_string()
            ));
        }

        Ok(())
    }
}

impl super::Converter for MarkdownConverter {
    fn convert(&self, input: &Path, output: &Path) -> Result<()> {
        if !input.exists() {
            return Err(crate::error::ConversionError::InvalidInput(
                format!("Input file does not exist: {}", input.display())
            ));
        }

        if let Some(parent) = output.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)?;
            }
        }

        let markdown = fs::read_to_string(input)?;
        let html = self.markdown_to_html(&markdown);

        match self.output_format {
            MarkdownOutputFormat::Html => {
                fs::write(output, html)?;
            }
            MarkdownOutputFormat::Pdf => {
                self.html_to_pdf(&html, output)?;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversions::Converter;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_md_to_html() {
        let mut input = NamedTempFile::new().unwrap();
        writeln!(input, "# Hello\n\nWorld").unwrap();

        let mut output = NamedTempFile::new().unwrap();
        let converter = MarkdownConverter::new(MarkdownOutputFormat::Html, true, false, None);
        let result = converter.convert(input.path(), output.path());
        assert!(result.is_ok());

        let html = fs::read_to_string(output.path()).unwrap();
        assert!(html.contains("<h1>Hello</h1>"));
        assert!(html.contains("World"));
    }

    #[test]
    fn test_gfm_tables() {
        let mut input = NamedTempFile::new().unwrap();
        writeln!(input, "| A | B |\n|---|---|\n| 1 | 2 |").unwrap();

        let mut output = NamedTempFile::new().unwrap();
        let converter = MarkdownConverter::new(MarkdownOutputFormat::Html, true, false, None);
        let result = converter.convert(input.path(), output.path());
        assert!(result.is_ok());

        let html = fs::read_to_string(output.path()).unwrap();
        assert!(html.contains("<table>"));
    }
}