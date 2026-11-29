struct CoordinatePacker<const N: usize> {
  strides: [u32; N],
  next_strides: [u32; N],
}

impl<const N: usize> CoordinatePacker<N> {
  const fn from_sizes(sizes: &[u16; N]) -> Self {
    let mut strides = [1u32; N];
    let mut next_strides = [0u32; N];
    let mut total = 1;

    let mut i = 0;
    while i < N {
      strides[i] = total;
      total *= sizes[i] as u32;
      next_strides[i] = total;
      i += 1;
    }

    Self { strides, next_strides }
  }

  fn pack(&self, coords: &[u16; N]) -> u32 {
    coords.iter()
      .zip(&self.strides)
      .map(|(&x, &y)| u32::from(x) * y)
      .sum()
  }

  fn unpack(&self, packed: u32) -> [u16; N] {
    let mut n = packed;

    let mut out = [0u16; N];
    for (item, &stride) in out.iter_mut().zip(&self.strides).rev() {
      let rem = n / stride;
      *item = rem as u16;
      n -= rem * stride;
    }

    out
  }

  #[inline]
  fn neighbor<const AXIS: usize>(&self, index: u32, delta: i16) -> Option<u32> {
    const { assert!(AXIS < N, "AXIS out of bounds") };

    let stride = self.strides[AXIS];
    let next_stride = self.next_strides[AXIS];

    let pos = index % next_stride;
    let offset = i32::from(delta).cast_unsigned().wrapping_mul(stride);
    let new_pos = pos.wrapping_add(offset);

    if new_pos < next_stride {
      Some(index.wrapping_add(offset))
    } else {
      None
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn round_trip_2d() {
    const SIZES: [u16; 2] = [1024, 1024];
    const PACKER: CoordinatePacker<2> = CoordinatePacker::from_sizes(&SIZES);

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
    const SIZES: [u16; 3] = [96, 96, 96];
    const PACKER: CoordinatePacker<3> = CoordinatePacker::from_sizes(&SIZES);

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
    const SIZES: [u16; 3] = [96, 96, 96];
    const PACKER: CoordinatePacker<3> = CoordinatePacker::from_sizes(&SIZES);

    fn check_axis<const AXIS: usize>(packer: &CoordinatePacker<3>, sizes: &[u16; 3]) {
      let s = sizes[AXIS];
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
          coords[AXIS] = coord;
          let idx = packer.pack(&coords);

          let expected = expected_coord.map(|c| {
            let mut exp = base;
            exp[AXIS] = c;
            packer.pack(&exp)
          });

          assert_eq!(
            packer.neighbor::<AXIS>(idx, delta),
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
}

// i = x + y * width + z * width * height
// i = v[0] + s[1] * (v[1] + s[1] * s[2])

fn main() {
    println!("Hello, world!");
}
