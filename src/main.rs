mod cli;
mod fractal;
mod lattice;
mod output;
mod rng;
mod tree;
mod walk;

use clap::Parser;

use cli::{Args, Traversal};
use fractal::{fractal_tree2d, fractal_tree3d};
use lattice::CoordinatePacker;
use rng::Fmc256;
use tree::Tree;
use walk::{bfs, dfs, distort};

fn distort_fraction<const N: usize>(tree: &mut Tree, packer: &CoordinatePacker<N>, rng: &mut Fmc256, fraction: f64) {
  let cover = (fraction * tree.parent.len() as f64).round() as u32;
  distort(tree, packer, rng, cover);
}

fn traverse<const N: usize>(order: Traversal, tree: &Tree, packer: &CoordinatePacker<N>) -> Vec<u32> {
  match order {
    Traversal::Dfs => dfs(tree, packer),
    Traversal::Bfs => bfs(tree, packer),
  }
}

fn main() {
  let args = Args::parse();

  let mut rng = Fmc256::from_seed(&args.seed);
  const PACKER_2D: CoordinatePacker<2> = CoordinatePacker::new(12);
  const PACKER_3D: CoordinatePacker<3> = CoordinatePacker::new(8);

  println!("[INFO] Generating trees");
  let mut tree2d = fractal_tree2d(12, &PACKER_2D);
  let mut tree3d = fractal_tree3d(8, &PACKER_3D);

  println!("[INFO] Distorting trees");
  distort_fraction(&mut tree2d, &PACKER_2D, &mut rng, args.distort_img);
  distort_fraction(&mut tree3d, &PACKER_3D, &mut rng, args.distort_rgb);

  println!("[INFO] Traversing trees");
  let path2d = traverse(args.traverse_img, &tree2d, &PACKER_2D);
  let path3d = traverse(args.traverse_rgb, &tree3d, &PACKER_3D);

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
  if let Err(e) = output::write_png(&args.output, 4096, 4096, &buf) {
    eprintln!("[ERROR] Failed to write {}: {e}", args.output.display());
    std::process::exit(1);
  }
}
