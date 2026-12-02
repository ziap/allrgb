use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

pub fn write_bmp(
	path: impl AsRef<Path>,
	width: u32,
	height: u32,
	rgb: &[[u8; 3]],
) -> io::Result<()> {
	let mut writer = BufWriter::new(File::create(path)?);

  const OFFSET: u8 = 54;

  let pixel_bytes = width * height * 3;
  let file_size = (u32::from(OFFSET) + pixel_bytes).to_le_bytes();
  let w = (width as i32).to_le_bytes();
  let h = (-(height as i32)).to_le_bytes(); // negative = top-down row order
  let img_size = pixel_bytes.to_le_bytes();

  // BITMAPFILEHEADER (14 bytes)
  writer.write(b"BM")?;
  writer.write(&file_size)?;
  writer.write(&[0; 4])?;
  writer.write(&[OFFSET, 0, 0, 0])?;

  // BITMAPINFOHEADER (40 bytes)
  writer.write(&[40, 0, 0, 0])?;
  writer.write(&w)?;
  writer.write(&h)?;
  writer.write(&[1, 0])?;
  writer.write(&[24, 0])?;
  writer.write(&[0; 4])?;
  writer.write(&img_size)?;
  writer.write(&[0; 16])?;

  for &[r, g, b] in rgb {
    writer.write(&[b, g, r])?;
  }

  Ok({})
}
