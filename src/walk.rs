use std::collections::VecDeque;

use crate::lattice::CoordinatePacker;
use crate::rng::Fmc256;
use crate::tree::Tree;

pub fn dfs<const N: usize>(tree: &Tree, packer: &CoordinatePacker<N>) -> Vec<u32> {
	let mut stack = vec![tree.root];
	let mut path = Vec::<u32>::new();

	while let Some(node) = stack.pop() {
		path.push(node);
		stack.extend(
			packer
				.neighbors(node)
				.filter(|&adj| tree.parent[adj as usize] == node),
		);
	}

	path
}

pub fn bfs<const N: usize>(tree: &Tree, packer: &CoordinatePacker<N>) -> Vec<u32> {
	let mut queue = VecDeque::<u32>::new();
	queue.push_back(tree.root);
	let mut path = Vec::<u32>::new();

	while let Some(node) = queue.pop_front() {
		path.push(node);
		queue.extend(
			packer
				.neighbors(node)
				.filter(|&adj| tree.parent[adj as usize] == node),
		);
	}

	path
}

/// Origin-shift random walk: moves the root until `cover` distinct vertices have been visited.
pub fn distort<const N: usize>(
	tree: &mut Tree,
	packer: &CoordinatePacker<N>,
	rng: &mut Fmc256,
	cover: u32,
) {
	let mut covered = vec![false; tree.parent.len()];
	let mut covered_count = 1;

	let mut neighbors = Vec::<u32>::with_capacity(2 * N);

	covered[tree.root as usize] = true;
	while covered_count < cover {
		neighbors.clear();
		neighbors.extend(packer.neighbors(tree.root));

		let new_root = neighbors[rng.next_int(neighbors.len() as u64) as usize];
		tree.update_root(new_root);

		if !covered[new_root as usize] {
			covered[new_root as usize] = true;
			covered_count += 1;
		}
	}
}
