use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use png::{BitDepth, ColorType, Encoder, EncodingError};

/// Writes `rgb` (tightly packed 8-bit RGB, row-major) as a PNG.
pub fn write_png(
	path: impl AsRef<Path>,
	width: u32,
	height: u32,
	rgb: &[u8],
) -> Result<(), EncodingError> {
	let w = BufWriter::new(File::create(path)?);

	let mut encoder = Encoder::new(w, width, height);
	encoder.set_color(ColorType::Rgb);
	encoder.set_depth(BitDepth::Eight);

	let mut writer = encoder.write_header()?;
	writer.write_image_data(rgb)
}
