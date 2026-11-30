pub struct CoordinatePacker<const N: usize> {
  log_size: u8,
}

impl<const N: usize> CoordinatePacker<N> {
  pub const fn new(log_size: u8) -> Self {
    assert!(log_size <= 16, "log_size exceeds u16 coordinate range");
    assert!((log_size as usize) * N <= 32, "packed index exceeds u32");
    Self { log_size }
  }

  #[inline]
  pub fn pack(&self, coords: &[u16; N]) -> u32 {
    let shift = u32::from(self.log_size);
    let mut out = 0u32;

    for &c in coords.iter().rev() {
      out = (out << shift) | u32::from(c);
    }

    out
  }

  #[inline]
  pub fn unpack(&self, packed: u32) -> [u16; N] {
    let shift = u32::from(self.log_size);
    let mask = (1u32 << shift) - 1;
    let mut n = packed;

    let mut out = [0u16; N];
    for item in &mut out {
      *item = (n & mask) as u16;
      n >>= shift;
    }

    out
  }

  #[inline]
  fn neighbor(&self, index: u32, axis: u32, delta: i16) -> Option<u32> {
    let log_size = u32::from(self.log_size);
    let shift = axis * log_size;
    let mask: u32 = (1 << log_size) - 1;

    let coord = (index >> shift) & mask;
    let offset = i32::from(delta).cast_unsigned();
    let new_coord = coord.wrapping_add(offset);

    if new_coord <= mask {
      Some(index.wrapping_add(offset << shift))
    } else {
      None
    }
  }

  /// In-bounds axis-aligned neighbors of `index` (`-1` then `+1` per axis), without allocating.
  #[inline]
  pub fn neighbors(&self, index: u32) -> impl Iterator<Item = u32> + '_ {
    (0..N as u32).flat_map(move |axis| {
      [-1i16, 1]
        .into_iter()
        .filter_map(move |delta| self.neighbor(index, axis, delta))
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn round_trip_2d() {
    const SIZES: [u16; 2] = [1024, 1024];
    const PACKER: CoordinatePacker<2> = CoordinatePacker::new(10);

    let mut min = u32::MAX;
    let mut max = u32::MIN;

    for x in 0..SIZES[0] {
      for y in 0..SIZES[1] {
        let coords = [x, y];
        let packed = PACKER.pack(&coords);
        min = min.min(packed);
        max = max.max(packed);

        assert_eq!(PACKER.unpack(packed), coords, "round trip failed for {coords:?}");
      }
    }

    let prod: u32 = SIZES.iter().map(|&s| u32::from(s)).product();
    assert_eq!(min, 0);
    assert_eq!(max, prod - 1);
  }

  #[test]
  fn round_trip_3d() {
    const SIZES: [u16; 3] = [64, 64, 64];
    const PACKER: CoordinatePacker<3> = CoordinatePacker::new(6);

    let mut min = u32::MAX;
    let mut max = u32::MIN;

    for x in 0..SIZES[0] {
      for y in 0..SIZES[1] {
        for z in 0..SIZES[2] {
          let coords = [x, y, z];
          let packed = PACKER.pack(&coords);
          min = min.min(packed);
          max = max.max(packed);

          assert_eq!(PACKER.unpack(packed), coords, "round trip failed for {coords:?}");
        }
      }
    }

    let prod: u32 = SIZES.iter().map(|&s| u32::from(s)).product();
    assert_eq!(min, 0);
    assert_eq!(max, prod - 1);
  }

  #[test]
  fn neighbor_3d_cases() {
    const SIZES: [u16; 3] = [128, 128, 128];
    const PACKER: CoordinatePacker<3> = CoordinatePacker::new(7);

    fn check_axis<const AXIS: u32>(packer: &CoordinatePacker<3>, sizes: &[u16; 3]) {
      let s = sizes[AXIS as usize];
      let s_i = s as i16;

      let cases: [(u16, i16, Option<u16>); _] = [
        (0, 1, Some(1)),
        (0, -1, None),
        (0, s_i - 1, Some(s - 1)),
        (0, s_i, None),
        (1, -1, Some(0)),
        (1, 1, Some(2)),
        (1, s_i, None),
        (1, s_i + 1, None),
        (s - 2, 1, Some(s - 1)),
        (s - 1, 1, None),
        (s - 1, -1, Some(s - 2)),
        (s - 1, -s_i + 1, Some(0)),
        (s - 1, -s_i, None),
      ];

      let bases = [
        [0, 0, 0],
        [17, 42, 73],
        [sizes[0] - 1, sizes[1] - 1, sizes[2] - 1],
      ];

      for base in bases {
        for &(coord, delta, expected_coord) in &cases {
          let mut coords = base;
          coords[AXIS as usize] = coord;
          let idx = packer.pack(&coords);

          let expected = expected_coord.map(|c| {
            let mut exp = base;
            exp[AXIS as usize] = c;
            packer.pack(&exp)
          });

          assert_eq!(
            packer.neighbor(idx, AXIS, delta),
            expected,
            "failed on axis={AXIS}, coords={coords:?}, delta={delta}"
          );
        }
      }
    }

    check_axis::<0>(&PACKER, &SIZES);
    check_axis::<1>(&PACKER, &SIZES);
    check_axis::<2>(&PACKER, &SIZES);
  }

  #[test]
  fn neighbors_2d() {
    const PACKER: CoordinatePacker<2> = CoordinatePacker::new(4);
    let at = |x, y| PACKER.pack(&[x, y]);

    let corner: Vec<u32> = PACKER.neighbors(at(0, 0)).collect();
    assert_eq!(corner, [at(1, 0), at(0, 1)]);

    let edge: Vec<u32> = PACKER.neighbors(at(15, 7)).collect();
    assert_eq!(edge, [at(14, 7), at(15, 6), at(15, 8)]);

    let interior: Vec<u32> = PACKER.neighbors(at(5, 9)).collect();
    assert_eq!(interior, [at(4, 9), at(6, 9), at(5, 8), at(5, 10)]);
  }
}
