use image::{RgbImage, ImageBuffer};

fn main() {
    let mut img: RgbImage = ImageBuffer::new(100, 100);
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let r = (x * 255 / 100) as u8;
        let g = (y * 255 / 100) as u8;
        let b = 128;
        *pixel = image::Rgb([r, g, b]);
    }
    img.save("test_files/test.png").unwrap();
    println!("Created test.png");
}
