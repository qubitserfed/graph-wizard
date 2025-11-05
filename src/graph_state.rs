use std::collections::*;

pub struct Graph {
    n : usize,
    adj : Vec<BTreeSet<usize>>
}

impl Graph {
    pub fn from_edge_list(n : usize, edges : Vec<(usize, usize)>) -> Self {
        let mut adj = vec![BTreeSet::new(); n];
        for (u, v) in edges {
            adj[u].insert(v);
            adj[v].insert(u);
        }
        Graph { n, adj }
    }

    pub fn to_edge_list(&self) -> Vec<(usize, usize)> {
        let mut edges = Vec::new();
        if self.n > 0 {
            for u in 0 .. self.n {
                for v in &self.adj[u] {
                    if u < *v {
                        edges.push((u, *v));
                    }
                }
            }
        }
        edges
    }

    pub fn add_edge(&mut self, u : usize, v : usize) -> () {
        self.adj[u].insert(v);
        self.adj[v].insert(u);
    }

    pub fn new(n : usize) -> Self {
        Graph {
            n: n,
            adj: vec![BTreeSet::new(); n]
        }
    }

    pub fn neighbors(&self, u : usize) -> BTreeSet<usize> {
        return self.adj[u].clone();
    }

    pub fn local_comp(&mut self, u: usize) -> () {
        let u_neighbours = self.neighbors(u);

        for v in &u_neighbours {
            self.adj[*v] = self.adj[*v].symmetric_difference(&u_neighbours).cloned().collect();
        }
    }

    pub fn pivot(&mut self, u : usize, v : usize) -> () {
        self.local_comp(u);
        self.local_comp(v);
        self.local_comp(u);
    }
}
