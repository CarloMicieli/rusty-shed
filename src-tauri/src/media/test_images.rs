//! Real images for the tests: the validation decodes what it is given.

use image::{DynamicImage, ImageFormat};
use std::io::Cursor;

fn encode(format: ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::new_rgb8(32, 16)
        .write_to(&mut bytes, format)
        .expect("encode image");
    bytes.into_inner()
}

pub fn jpeg() -> Vec<u8> {
    encode(ImageFormat::Jpeg)
}

pub fn png() -> Vec<u8> {
    encode(ImageFormat::Png)
}

pub fn webp() -> Vec<u8> {
    encode(ImageFormat::WebP)
}

pub fn avif() -> Vec<u8> {
    encode(ImageFormat::Avif)
}
