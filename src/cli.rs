use std::path::Path;

use clap::{Parser, ValueEnum};

#[derive(Parser)]
#[command(about = "Generate an allRGB image by pairing a 2D and a 3D spanning-tree traversal")]
pub struct Args {
  /// RNG seed as hex, up to 256 bits (64 digits)
  #[arg(short, long, value_parser = parse_seed, default_value = "2a")]
  pub seed: [u64; 4],

  /// Output PNG path
  #[arg(short, long, default_value = "result.png")]
  pub output: Box<Path>,

  /// Fraction of image pixels the distortion walk must visit (0.0 to 1.0)
  #[arg(long, value_parser = parse_fraction, default_value_t = 1.0)]
  pub distort_img: f64,

  /// Fraction of RGB cube colors the distortion walk must visit (0.0 to 1.0)
  #[arg(long, value_parser = parse_fraction, default_value_t = 1.0)]
  pub distort_rgb: f64,

  /// Traversal order over the image tree
  #[arg(long, value_enum, default_value_t = Traversal::Dfs)]
  pub traverse_img: Traversal,

  /// Traversal order over the RGB tree
  #[arg(long, value_enum, default_value_t = Traversal::Dfs)]
  pub traverse_rgb: Traversal,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Traversal {
  Dfs,
  Bfs,
}

/// Parses a big-endian hex number into `[u64; 4]`, most significant limb first,
/// so `2a` becomes `[0, 0, 0, 0x2a]`.
fn parse_seed(s: &str) -> Result<[u64; 4], String> {
  if s.is_empty() {
    return Err("seed is empty".into());
  }
  if s.len() > 64 {
    return Err(format!("seed has {} hex digits, at most 64 (256 bits) allowed", s.len()));
  }
  if !s.bytes().all(|b| b.is_ascii_hexdigit()) {
    return Err(format!("seed `{s}` is not a hex number"));
  }

  let padded = format!("{s:0>64}");
  let mut seed = [0u64; 4];
  for (limb, chunk) in seed.iter_mut().zip(padded.as_bytes().chunks(16)) {
    // Chunks are ASCII hex digits, validated above.
    *limb = u64::from_str_radix(std::str::from_utf8(chunk).unwrap(), 16).unwrap();
  }

  Ok(seed)
}

fn parse_fraction(s: &str) -> Result<f64, String> {
  let x: f64 = s.parse().map_err(|_| format!("`{s}` is not a number"))?;
  if (0.0..=1.0).contains(&x) {
    Ok(x)
  } else {
    Err(format!("`{s}` is outside 0.0 to 1.0"))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn seed_parsing() {
    assert_eq!(parse_seed("2a"), Ok([0, 0, 0, 0x2a]));
    assert!(parse_seed("1_0000000000000000").is_err());
    assert_eq!(parse_seed("10000000000000000"), Ok([0, 0, 1, 0]));
    assert_eq!(parse_seed(&"f".repeat(64)), Ok([u64::MAX; 4]));
    assert!(parse_seed(&"f".repeat(65)).is_err());
    assert!(parse_seed("").is_err());
    assert!(parse_seed("0x").is_err());
    assert!(parse_seed("xyz").is_err());
  }

  #[test]
  fn fraction_parsing() {
    assert_eq!(parse_fraction("0"), Ok(0.0));
    assert_eq!(parse_fraction("1.0"), Ok(1.0));
    assert_eq!(parse_fraction("0.5"), Ok(0.5));
    assert!(parse_fraction("1.01").is_err());
    assert!(parse_fraction("-0.1").is_err());
    assert!(parse_fraction("NaN").is_err());
    assert!(parse_fraction("abc").is_err());
  }

  #[test]
  fn clap_definition_is_valid() {
    use clap::CommandFactory;
    Args::command().debug_assert();
  }
}
