use crate::lattice::CoordinatePacker;
use crate::tree::{Edge, Tree};

struct StackFrame {
  log_size: u16,
  origin: [u16; 2],
  direction: [u16; 2],
}

pub fn fractal_tree2d(log_size: u16, packer: &CoordinatePacker<2>) -> Tree {
  let mut edges: Vec<Edge> = Vec::new();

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

  let mid: u16 = (1 << (log_size - 1)) - 1;
  Tree::from_edges(&edges, packer.pack(&[mid, mid]))
}
