pub struct Fmc256 {
  state: [u64; 4],
}

impl Fmc256 {
  const MUL: u128 = 0xfff50ea19bd7a2c5;
  const BAD_STATE: [u64; 4] = [u64::MAX, u64::MAX, u64::MAX, (Self::MUL - 1) as u64];

  pub fn from_seed(seed: &[u64; 4]) -> Self {
    let mut state = *seed;
    let mut rc = Self::MUL as u64;

    for _ in 0..2 {
      let mut carry = u128::from(state[3]);
      for i in 0..3 {
        rc = rc.wrapping_mul(Self::MUL as u64);
        carry += u128::from(state[i]) * Self::MUL + u128::from(rc);
        let lo = carry as u64;
        carry >>= 64;

        state[i] = lo;
        state[(i + 1) % 3] ^= lo;
        state[(i + 2) % 3] ^= lo;
      }

      state[3] = carry as u64;
    }

    if state == Self::BAD_STATE {
      state[0] ^= 1;
    }

    Fmc256 { state }
  }

  #[inline]
  pub fn next(&mut self) -> u64 {
    let result = self.state[2] ^ self.state[3];
    let m = u128::from(self.state[0]) * Self::MUL + u128::from(self.state[3]);
    self.state[0] = self.state[1];
    self.state[1] = self.state[2];
    self.state[2] = m as u64;
    self.state[3] = (m >> 64) as u64;
    result
  }

  #[inline]
  pub fn next_int(&mut self, range: u64) -> u64 {
    let m = u128::from(self.next()) * u128::from(range);
    (m >> 64) as u64
  }
}
