use crate::lattice::CoordinatePacker;
use crate::tree::{Edge, Tree};

const NEG: u16 = u16::MAX; // -1 in two's complement u16

/// Precomputed `(u, v, w)` bases for the 8 reachable right-handed orientations.
const BASES: [[[u16; 3]; 3]; 8] = [
  [[1, 0, 0],   [0, 1, 0],   [0, 0, 1]],   // 0
  [[1, 0, 0],   [0, NEG, 0], [0, 0, NEG]], // 1
  [[NEG, 0, 0], [0, 1, 0],   [0, 0, NEG]], // 2
  [[NEG, 0, 0], [0, NEG, 0], [0, 0, 1]],   // 3
  [[0, 1, 0],   [1, 0, 0],   [0, 0, NEG]], // 4
  [[0, 1, 0],   [NEG, 0, 0], [0, 0, 1]],   // 5
  [[0, NEG, 0], [1, 0, 0],   [0, 0, 1]],   // 6
  [[0, NEG, 0], [NEG, 0, 0], [0, 0, NEG]], // 7
];

/// `TRANSITIONS[orient][oct]` for octant `(a, b, c)` encoded as `(a << 2) | (b << 1) | c`.
const TRANSITIONS: [[u8; 8]; 8] = [
  [0, 4, 6, 1, 5, 2, 3, 7],
  [1, 6, 4, 0, 7, 3, 2, 5],
  [2, 5, 7, 3, 4, 0, 1, 6],
  [3, 7, 5, 2, 6, 1, 0, 4],
  [4, 0, 2, 5, 1, 6, 7, 3],
  [5, 2, 0, 4, 3, 7, 6, 1],
  [6, 1, 3, 7, 0, 4, 5, 2],
  [7, 3, 1, 6, 2, 5, 4, 0],
];

#[inline]
fn vadd(a: [u16; 3], b: [u16; 3]) -> [u16; 3] {
  [a[0].wrapping_add(b[0]), a[1].wrapping_add(b[1]), a[2].wrapping_add(b[2])]
}

#[inline]
fn vsub(a: [u16; 3], b: [u16; 3]) -> [u16; 3] {
  [a[0].wrapping_sub(b[0]), a[1].wrapping_sub(b[1]), a[2].wrapping_sub(b[2])]
}

#[inline]
fn vmul(a: [u16; 3], s: u16) -> [u16; 3] {
  [a[0].wrapping_mul(s), a[1].wrapping_mul(s), a[2].wrapping_mul(s)]
}

struct StackFrame {
  log_size: u16,
  orient: u8,
  origin: [u16; 3],
}

pub fn fractal_tree3d(log_size: u16, packer: &CoordinatePacker<3>) -> Tree {
  let mut edges: Vec<Edge> = Vec::new();

  let mut stack = vec![StackFrame {
    log_size,
    orient: 0,
    origin: [0, 0, 0],
  }];

  while let Some(frame) = stack.pop() {
    if frame.log_size == 0 {
      continue;
    }

    let o = frame.origin;
    let [u, v, w] = BASES[frame.orient as usize];

    let log_half = frame.log_size - 1;
    let half: u16 = 1 << log_half;
    let end: u16 = (1 << frame.log_size) - 1;

    let diag = vadd(vadd(u, v), w);
    let m = vadd(o, vmul(diag, half));

    let p000 = packer.pack(&vsub(m, diag));
    let p001 = packer.pack(&vsub(m, vadd(u, v)));
    let p010 = packer.pack(&vsub(m, vadd(u, w)));
    let p011 = packer.pack(&vsub(m, u));
    let p100 = packer.pack(&vsub(m, vadd(v, w)));
    let p101 = packer.pack(&vsub(m, v));
    let p110 = packer.pack(&vsub(m, w));
    let p111 = packer.pack(&m);

    edges.extend_from_slice(&[
      Edge { vertex_from: p001, vertex_to: p000 },
      Edge { vertex_from: p010, vertex_to: p000 },
      Edge { vertex_from: p011, vertex_to: p001 },
      Edge { vertex_from: p100, vertex_to: p000 },
      Edge { vertex_from: p101, vertex_to: p001 },
      Edge { vertex_from: p110, vertex_to: p010 },
      Edge { vertex_from: p111, vertex_to: p011 },
    ]);

    if log_half > 0 {
      let ue = vmul(u, end);
      let ve = vmul(v, end);
      let we = vmul(w, end);
      let next = TRANSITIONS[frame.orient as usize];

      let origins = [
        o,
        vadd(o, we),
        vadd(o, ve),
        vadd(vadd(o, ve), we),
        vadd(o, ue),
        vadd(vadd(o, ue), we),
        vadd(vadd(o, ue), ve),
        vadd(vadd(vadd(o, ue), ve), we),
      ];

      for oct in 0..8 {
        stack.push(StackFrame {
          log_size: log_half,
          orient: next[oct],
          origin: origins[oct],
        });
      }
    }
  }

  let mid: u16 = (1 << (log_size - 1)) - 1;
  Tree::from_edges(&edges, packer.pack(&[mid, mid, mid]))
}
