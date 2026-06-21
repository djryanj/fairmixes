// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::Image;

#[cfg(feature = "splash-image")]
pub fn splash_image() -> Image {
    use std::io::Cursor;
    use image_crate::ImageReader;
    use slint::{Rgb8Pixel, SharedPixelBuffer};

    let image_bytes = include_bytes!(env!("FAIRCAMP_SPLASH_IMAGE"));

    let image = ImageReader::new(Cursor::new(image_bytes))
        .with_guessed_format()
        .unwrap()
        .decode()
        .unwrap()
        .into_rgb8();

    let shared_pixel_buffer = SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(
        image.as_raw(),
        image.width(),
        image.height()
    );

    Image::from_rgb8(shared_pixel_buffer)
}

// If no custom splash image is requested we use our default svg

#[cfg(not(feature = "splash-image"))]
pub fn splash_image() -> Image {
    let svg_bytes = include_bytes!("../ui/images/splash.svg");
    Image::load_from_svg_data(svg_bytes).unwrap()
}
