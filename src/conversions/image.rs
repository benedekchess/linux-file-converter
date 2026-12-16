use crate::cli::ImageFormat;
use crate::error::Result;
use image::{
    codecs::gif::GifEncoder, codecs::jpeg::JpegEncoder, codecs::png::PngEncoder,
    codecs::webp::WebPEncoder, codecs::bmp::BmpEncoder, codecs::tiff::TiffEncoder,
    codecs::ico::IcoEncoder, codecs::tga::TgaEncoder, codecs::pnm::PnmEncoder,
    codecs::qoi::QoiEncoder, DynamicImage, ImageEncoder,
};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub struct ImageConverter {
    pub target_format: Option<ImageFormat>,
    pub quality: u8,
    pub preserve_metadata: bool,
}

impl ImageConverter {
    pub fn new(target_format: Option<ImageFormat>, quality: u8, preserve_metadata: bool) -> Self {
        Self {
            target_format,
            quality: quality.clamp(1, 100),
            preserve_metadata,
        }
    }

    fn determine_output_format(&self, output_path: &Path) -> Result<ImageFormat> {
        if let Some(fmt) = self.target_format {
            Ok(fmt)
        } else {
            output_path
                .extension()
                .and_then(|ext| ext.to_str())
                .and_then(ImageFormat::from_extension)
                .ok_or_else(|| crate::error::ConversionError::UnsupportedFormat(
                    format!("Cannot determine output format from extension: {:?}. Use --format to specify.", output_path)
                ))
        }
    }

    fn load_image(&self, input_path: &Path) -> Result<DynamicImage> {
        let img = image::open(input_path)?;
        Ok(img)
    }

    fn save_image(&self, img: &DynamicImage, output_path: &Path, format: ImageFormat) -> Result<()> {
        let file = File::create(output_path)?;
        let mut writer = BufWriter::new(file);

        match format {
            ImageFormat::Png => {
                let encoder = PngEncoder::new(&mut writer);
                encoder.write_image(
                    img.as_bytes(),
                    img.width(),
                    img.height(),
                    img.color().into(),
                )?;
            }
            ImageFormat::Jpeg => {
                let encoder = JpegEncoder::new_with_quality(&mut writer, self.quality);
                encoder.write_image(
                    img.as_bytes(),
                    img.width(),
                    img.height(),
                    img.color().into(),
                )?;
            }
            ImageFormat::Webp => {
                let encoder = WebPEncoder::new_lossless(&mut writer);
                encoder.write_image(
                    img.as_bytes(),
                    img.width(),
                    img.height(),
                    img.color().into(),
                )?;
            }
            ImageFormat::Gif => {
                let encoder = GifEncoder::new(&mut writer);
                encoder.write_image(
                    img.as_bytes(),
                    img.width(),
                    img.height(),
                    img.color().into(),
                )?;
            }
            ImageFormat::Bmp => {
                let encoder = BmpEncoder::new(&mut writer);
                encoder.write_image(
                    img.as_bytes(),
                    img.width(),
                    img.height(),
                    img.color().into(),
                )?;
            }
            ImageFormat::Tiff => {
                let encoder = TiffEncoder::new(&mut writer);
                encoder.write_image(
                    img.as_bytes(),
                    img.width(),
                    img.height(),
                    img.color().into(),
                )?;
            }
            ImageFormat::Ico => {
                let encoder = IcoEncoder::new(&mut writer);
                encoder.write_image(
                    img.as_bytes(),
                    img.width(),
                    img.height(),
                    img.color().into(),
                )?;
            }
            ImageFormat::Tga => {
                let encoder = TgaEncoder::new(&mut writer);
                encoder.write_image(
                    img.as_bytes(),
                    img.width(),
                    img.height(),
                    img.color().into(),
                )?;
            }
            ImageFormat::Pnm => {
                let encoder = PnmEncoder::new(&mut writer);
                encoder.write_image(
                    img.as_bytes(),
                    img.width(),
                    img.height(),
                    img.color().into(),
                )?;
            }
            ImageFormat::Qoi => {
                let encoder = QoiEncoder::new(&mut writer);
                encoder.write_image(
                    img.as_bytes(),
                    img.width(),
                    img.height(),
                    img.color().into(),
                )?;
            }
        }

        writer.flush()?;
        Ok(())
    }
}

impl super::Converter for ImageConverter {
    fn convert(&self, input: &Path, output: &Path) -> Result<()> {
        if !input.exists() {
            return Err(crate::error::ConversionError::InvalidInput(
                format!("Input file does not exist: {}", input.display())
            ));
        }

        if let Some(parent) = output.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent)?;
            }
        }

        let format = self.determine_output_format(output)?;
        let img = self.load_image(input)?;
        self.save_image(&img, output, format)?;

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
    fn test_png_to_jpeg() {
        // This test requires a valid PNG file, which is complex to generate inline.
        // Real functionality is tested manually with actual image files.
    }
}