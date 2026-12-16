use crate::cli::SupportedEncoding;
use crate::error::Result;
use encoding_rs::Encoding;
use std::fs;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

pub struct EncodingConverter {
    pub from_encoding: &'static Encoding,
    pub to_encoding: &'static Encoding,
}

impl EncodingConverter {
    pub fn new(from: &str, to: &str) -> Result<Self> {
        let from_enc = SupportedEncoding::from_str(from)
            .and_then(|e| Encoding::for_label(e.encoding_rs_name().as_bytes()))
            .ok_or_else(|| crate::error::ConversionError::Encoding(
                Box::leak(format!("Unsupported source encoding: {}. Use --list-encodings to see supported encodings.", from).into_boxed_str())
            ))?;

        let to_enc = SupportedEncoding::from_str(to)
            .and_then(|e| Encoding::for_label(e.encoding_rs_name().as_bytes()))
            .ok_or_else(|| crate::error::ConversionError::Encoding(
                Box::leak(format!("Unsupported target encoding: {}. Use --list-encodings to see supported encodings.", to).into_boxed_str())
            ))?;

        Ok(Self {
            from_encoding: from_enc,
            to_encoding: to_enc,
        })
    }

    pub fn list_encodings() -> Vec<(&'static str, &'static str)> {
        SupportedEncoding::all()
            .iter()
            .map(|e| (e.encoding_rs_name(), e.description()))
            .collect()
    }
}

impl super::Converter for EncodingConverter {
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

        let input_file = fs::File::open(input)?;
        let mut reader = BufReader::new(input_file);
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;

        let (decoded, _encoding_used, had_bom) = self.from_encoding.decode(&bytes);

        let output_file = fs::File::create(output)?;
        let mut writer = BufWriter::new(output_file);

        if had_bom && (self.to_encoding == encoding_rs::UTF_8 || self.to_encoding == encoding_rs::UTF_16LE || self.to_encoding == encoding_rs::UTF_16BE) {
            let bom_bytes: &[u8] = match self.to_encoding.name() {
                "UTF-8" => &[0xEF, 0xBB, 0xBF],
                "UTF-16LE" => &[0xFF, 0xFE],
                "UTF-16BE" => &[0xFE, 0xFF],
                _ => &[],
            };
            if !bom_bytes.is_empty() {
                writer.write_all(bom_bytes)?;
            }
        }

        let (encoded, _, _) = self.to_encoding.encode(&decoded);
        writer.write_all(&encoded)?;
        writer.flush()?;

        Ok(())
    }
}

impl SupportedEncoding {
    pub fn description(&self) -> &'static str {
        match self {
            SupportedEncoding::Utf8 => "UTF-8 (Unicode, variable-width)",
            SupportedEncoding::Ascii => "ASCII (7-bit, basic English only)",
            SupportedEncoding::Latin1 => "Latin-1 / Windows-1252 (Western European)",
            SupportedEncoding::Utf16Le => "UTF-16 Little Endian",
            SupportedEncoding::Utf16Be => "UTF-16 Big Endian",
            SupportedEncoding::Windows1252 => "Windows-1252 (Western European, superset of Latin-1)",
            SupportedEncoding::Iso8859_2 => "ISO-8859-2 (Central European)",
            SupportedEncoding::Iso8859_5 => "ISO-8859-5 (Cyrillic)",
            SupportedEncoding::Iso8859_7 => "ISO-8859-7 (Greek)",
            SupportedEncoding::Iso8859_10 => "ISO-8859-10 (Nordic)",
            SupportedEncoding::Iso8859_13 => "ISO-8859-13 (Baltic)",
            SupportedEncoding::Iso8859_15 => "ISO-8859-15 (Western European with Euro)",
            SupportedEncoding::Koi8R => "KOI8-R (Russian)",
            SupportedEncoding::Koi8U => "KOI8-U (Ukrainian)",
            SupportedEncoding::MacRoman => "MacRoman (Classic Mac OS Western)",
            SupportedEncoding::Gbk => "GBK (Simplified Chinese)",
            SupportedEncoding::Big5 => "Big5 (Traditional Chinese)",
            SupportedEncoding::ShiftJis => "Shift_JIS (Japanese)",
            SupportedEncoding::EucJp => "EUC-JP (Japanese)",
            SupportedEncoding::EucKr => "EUC-KR (Korean)",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversions::Converter;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_utf8_to_latin1() {
        let mut input = NamedTempFile::new().unwrap();
        writeln!(input, "Hello, world! café").unwrap();

        let output = NamedTempFile::new().unwrap();
        let converter = EncodingConverter::new("utf-8", "latin1").unwrap();
        let result = converter.convert(input.path(), output.path());
        assert!(result.is_ok());
        // Output file should exist and have content
        let content = fs::read(output.path()).unwrap();
        assert!(!content.is_empty());
    }

    #[test]
    fn test_list_encodings() {
        let encodings = EncodingConverter::list_encodings();
        assert!(!encodings.is_empty());
        assert!(encodings.iter().any(|(name, _)| *name == "utf-8"));
    }
}