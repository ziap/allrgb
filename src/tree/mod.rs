mod graph;

use graph::Graph;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
  pub vertex_from: u32,
  pub vertex_to: u32,
}

pub struct Tree {
  pub parent: Box<[u32]>,
  pub root: u32,
}

impl Tree {
  const NIL: u32 = u32::MAX;

  pub fn from_edges(edges: &[Edge], root: u32) -> Self {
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

  pub fn update_root(&mut self, new_root: u32) {
    self.parent[self.root as usize] = new_root;
    self.parent[new_root as usize] = new_root;
    self.root = new_root;
  }
}
