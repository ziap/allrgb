pub struct Tree {
	pub parent: Box<[u32]>,
	pub root: u32,
}

impl Tree {
	pub fn update_root(&mut self, new_root: u32) {
		self.parent[self.root as usize] = new_root;
		self.parent[new_root as usize] = new_root;
		self.root = new_root;
	}
}
