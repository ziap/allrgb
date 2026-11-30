mod fractal;
mod lattice;
mod output;
mod rng;
mod tree;
mod walk;

use fractal::{fractal_tree2d, fractal_tree3d};
use lattice::CoordinatePacker;
use rng::Fmc256;
use walk::{bfs, dfs, distort};

fn main() {
  let mut rng = Fmc256::from_seed(&[0, 0, 0, 42]);
  const PACKER_2D: CoordinatePacker<2> = CoordinatePacker::new(12);
  const PACKER_3D: CoordinatePacker<3> = CoordinatePacker::new(8);

  println!("[INFO] Generating tree");
  let mut tree2d = fractal_tree2d(12, &PACKER_2D);
  let tree3d = fractal_tree3d(8, &PACKER_3D);

  println!("[INFO] Distorting tree");
  distort(&mut tree2d, &PACKER_2D, &mut rng, 1 << 23);
  // distort(&mut tree3d, &PACKER_3D, &mut rng, 1 << 24);

  println!("[INFO] Traversing tree");
  let path2d = bfs(&tree2d, &PACKER_2D);
  let path3d = dfs(&tree3d, &PACKER_3D);

  println!("[INFO] Writing image");
  let mut buf = vec![0u8; (1 << 24) * 3];
  for (&index2d, &index3d) in path2d.iter().zip(&path3d) {
    let [r, g, b] = PACKER_3D.unpack(index3d);
    let v = (index2d as usize) * 3;
    buf[v + 0] = r as u8;
    buf[v + 1] = g as u8;
    buf[v + 2] = b as u8;
  }

  println!("[INFO] Saving image");
  output::write_png("result.png", 4096, 4096, &buf).unwrap();
}
