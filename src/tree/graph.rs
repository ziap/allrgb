use super::Edge;

/// Undirected graph in CSR form; only used to orient edges into a `Tree`.
pub(super) struct Graph {
  adjacency: Box<[u32]>,
  offsets: Box<[u32]>,
}

impl Graph {
  pub(super) fn from_edges(edges: &[Edge]) -> Self {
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

  pub(super) fn num_vertices(&self) -> usize {
    self.offsets.len() - 1
  }

  pub(super) fn adjacent(&self, vertex: u32) -> &[u32] {
    let l = self.offsets[vertex as usize] as usize;
    let r = self.offsets[(vertex + 1) as usize] as usize;
    &self.adjacency[l..r]
  }
}
