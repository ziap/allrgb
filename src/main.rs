use std::array;

struct CoordinatePacker<const N: usize> {
  log_size: u8,
}

impl<const N: usize> CoordinatePacker<N> {
  const fn new(log_size: u8) -> Self {
    assert!(log_size <= 16, "log_size exceeds u16 coordinate range");
    assert!((log_size as usize) * N <= 32, "packed index exceeds u32");
    Self { log_size }
  }

  #[inline]
  fn pack(&self, coords: &[u16; N]) -> u32 {
    let shift = u32::from(self.log_size);
    let mut out = 0u32;

    for &c in coords.iter().rev() {
      out = (out << shift) | u32::from(c);
    }

    out
  }

  #[inline]
  fn unpack(&self, packed: u32) -> [u16; N] {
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
  fn neighbor<const AXIS: usize>(&self, index: u32, delta: i16) -> Option<u32> {
    const { assert!(AXIS < N, "AXIS out of bounds") };

    let log_size = u32::from(self.log_size);
    let shift = (AXIS as u32) * log_size;
    let mask = (1u32 << log_size) - 1;

    let coord = (index >> shift) & mask;
    let offset = i32::from(delta).cast_unsigned();
    let new_coord = coord.wrapping_add(offset);

    if new_coord <= mask {
      Some(index.wrapping_add(offset << shift))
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

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Edge {
  vertex_from: u32,
  vertex_to: u32,
}

struct Graph {
  adjacency: Box<[u32]>,
  offsets: Box<[u32]>,
}

impl Graph {
  fn from_edges(edges: &[Edge]) -> Self {
    let mut undirected: Vec<Edge> = edges.iter().copied().chain(edges.iter().map(|e| Edge {
      vertex_from: e.vertex_to,
      vertex_to: e.vertex_from,
    })).collect();

    undirected.sort();
    undirected.dedup();

    let num_vertices = undirected.last().map_or(0, |edge| edge.vertex_from + 1);
    let mut offsets: Vec<u32> = Vec::with_capacity((num_vertices + 1) as usize);

    for (i, edge) in undirected.iter().enumerate() {
      while offsets.len() <= edge.vertex_from as usize {
        offsets.push(i as u32);
      }
    }

    offsets.push(undirected.len() as u32);

    Self {
      adjacency: undirected.iter().map(|e| e.vertex_to).collect(),
      offsets: offsets.into(),
    }
  }

  fn num_vertices(&self) -> usize {
    self.offsets.len() - 1
  }

  fn adjacent(&self, vertex: u32) -> &[u32] {
    let l = self.offsets[vertex as usize] as usize;
    let r = self.offsets[(vertex + 1) as usize] as usize;
    &self.adjacency[l..r]
  }
}

struct Tree {
  parent: Box<[u32]>,
  root: u32,
}

impl Tree {
  const NIL: u32 = u32::MAX;

  fn from_edges(edges: &[Edge], root: u32) -> Self {
    let graph = Graph::from_edges(edges);

    let mut parent: Box<[u32]> = vec![Self::NIL; graph.num_vertices()].into();
    let mut stack = vec![root];
    parent[root as usize] = root;

    while let Some(node) = stack.pop() {
      for &child in graph.adjacent(node) {
        let index = child as usize;
        if parent[index] < Self::NIL {
          continue;
        }
        parent[index] = node;
        stack.push(child);
      }
    }

    Tree { parent, root }
  }

  fn num_nodes(&self) -> usize {
    self.parent.len()
  }

  fn update_root(&mut self, new_root: u32) {
    self.parent[self.root as usize] = new_root;
    self.root = new_root;
  }
}

struct Fmc256 {
  state: [u64; 4],
}

impl Fmc256 {
  const MUL: u128 = 0xfff50ea19bd7a2c5;
  const BAD_STATE: [u64; 4] = [u64::MAX, u64::MAX, u64::MAX, (Self::MUL - 1) as u64];

  fn from_seed(seed: &[u64; 4]) -> Self {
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
  fn next(&mut self) -> u64 {
    let result = self.state[2] ^ self.state[3];
    let m = u128::from(self.state[0]) * Self::MUL + u128::from(self.state[3]);
    self.state[0] = self.state[1];
    self.state[1] = self.state[2];
    self.state[2] = m as u64;
    self.state[3] = (m >> 64) as u64;
    result
  }

  #[inline]
  fn next_int(&mut self, range: u64) -> u64 {
    let m = u128::from(self.next()) * u128::from(range);
    (m >> 64) as u64
  }
}

struct BoundedList<T: Default, const N: usize> {
  items: [T; N],
  len: usize,
}

impl<T: Default, const N: usize> BoundedList<T, N> {
  fn empty() -> Self {
    Self {
      items: array::from_fn(|_| T::default()),
      len: 0,
    }
  }

  fn push(&mut self, item: T) {
    self.items[self.len] = item;
    self.len += 1;
  }
}

fn fractal_tree2d(log_size: u16, packer: &CoordinatePacker<2>) -> Tree {
  let mut edges: Vec<Edge> = Vec::new();

  #[derive(Debug)]
  struct StackFrame {
    log_size: u16,
    origin: [u16; 2],
    direction: [u16; 2],
  }

  let mut stack = vec![StackFrame {
    log_size,
    origin: [0, 0],
    direction: [1, 0],
  }];

  while let Some(frame) = stack.pop() {
    let [x, y] = frame.origin;
    let [ux, uy] = frame.direction;
    let [vx, vy] = [uy.wrapping_neg(), ux];

    let log_half = frame.log_size - 1;
    let half: u16 = 1 << log_half;
    let end: u16 = (1 << frame.log_size) - 1;

    let mx = x.wrapping_add(ux.wrapping_add(vx).wrapping_mul(half));
    let my = y.wrapping_add(uy.wrapping_add(vy).wrapping_mul(half));

    let ex = x.wrapping_add(ux.wrapping_add(vx).wrapping_mul(end));
    let ey = y.wrapping_add(uy.wrapping_add(vy).wrapping_mul(end));

    // p0 = m - u - v, p1 = m - u, p2 = m - v, p3 = m
    let p0 = packer.pack(&[
      mx.wrapping_sub(ux).wrapping_sub(vx),
      my.wrapping_sub(uy).wrapping_sub(vy),
    ]);
    let p1 = packer.pack(&[mx.wrapping_sub(ux), my.wrapping_sub(uy)]);
    let p2 = packer.pack(&[mx.wrapping_sub(vx), my.wrapping_sub(vy)]);
    let p3 = packer.pack(&[mx, my]);

    edges.extend_from_slice(&[
      Edge { vertex_from: p1, vertex_to: p0 },
      Edge { vertex_from: p2, vertex_to: p0 },
      Edge { vertex_from: p3, vertex_to: p1 },
    ]);

    if log_half > 0 {
      stack.extend([
        StackFrame {
          log_size: log_half,
          origin: [x, y],
          direction: [ux, uy],
        },
        StackFrame {
          log_size: log_half,
          origin: [
            x.wrapping_add(ux.wrapping_mul(end)),
            y.wrapping_add(uy.wrapping_mul(end)),
          ],
          direction: [vx, vy],
        },
        StackFrame {
          log_size: log_half,
          origin: [ex, ey],
          direction: [ux.wrapping_neg(), uy.wrapping_neg()],
        },
        StackFrame {
          log_size: log_half,
          origin: [
            x.wrapping_add(vx.wrapping_mul(end)),
            y.wrapping_add(vy.wrapping_mul(end)),
          ],
          direction: [vx.wrapping_neg(), vy.wrapping_neg()],
        },
      ]);
    }
  }

  Tree::from_edges(&edges, 0)
}

fn main() {
  const PACKER: CoordinatePacker<2> = CoordinatePacker::new(4);

  let tree = fractal_tree2d(4, &PACKER);
  dbg!(tree.num_nodes());


  // for y in 0..SIZE {
  //   for x in 1..SIZE {
  //     edges.push(Edge {
  //       vertex_from: PACKER.pack(&[x, y]),
  //       vertex_to: PACKER.pack(&[x - 1, y]),
  //     });
  //   }
  // }

  // for y in 1..SIZE {
  //   edges.push(Edge {
  //     vertex_from: PACKER.pack(&[0, y]),
  //     vertex_to: PACKER.pack(&[0, y - 1]),
  //   });
  // }

  // let mut rng = Fmc256::from_seed(&[0, 0, 0, 42]);
  // let mut tree = Tree::from_edges(&edges, 0);
  // let mut visited = vec![false; tree.num_nodes()];
  // let mut visited_count = 1;
  // 
  // visited[tree.root as usize] = true;
  // while visited_count < tree.num_nodes() {
  //   let candidates = [
  //     PACKER.neighbor::<0>(tree.root, -1),
  //     PACKER.neighbor::<0>(tree.root, 1),
  //     PACKER.neighbor::<1>(tree.root, -1),
  //     PACKER.neighbor::<1>(tree.root, 1),
  //   ];

  //   let mut neighbors = BoundedList::<u32, 4>::empty();
  //   for candidate in candidates {
  //     if let Some(node) = candidate {
  //       neighbors.push(node);
  //     }
  //   }

  //   let new_root = neighbors.items[rng.next_int(neighbors.len as u64) as usize];
  //   tree.update_root(new_root);

  //   if !visited[new_root as usize] {
  //     visited[new_root as usize] = true;
  //     visited_count += 1;
  //   }
  // }

  for (u, &v) in tree.parent.iter().enumerate() {
    let child = PACKER.unpack(u as u32);
    let parent = PACKER.unpack(v);

    println!("[{child:?}, {parent:?}],");
  }
}
