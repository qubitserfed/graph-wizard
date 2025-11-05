use pyo3::prelude::*;
mod graph_state;


/// A Python module implemented in Rust.
#[pymodule]
mod graph_wizard {
    use super::graph_state::Graph;
    use pyo3::prelude::*;

    #[pyclass]
    struct PyGraph {
        graph: Graph,
    }
    
    #[pymethods]
    impl PyGraph {
        #[new]
        fn new(n: usize) -> Self {
            PyGraph {
                graph: Graph::new(n),
            }
        }

        #[staticmethod]
        fn from_edge_list(n: usize, edges: Vec<(usize, usize)>) -> Self {
            PyGraph {
                graph: Graph::from_edge_list(n, edges),
            }
        }

        fn add_edge(&mut self, u: usize, v: usize) {
            self.graph.add_edge(u, v);
        }

        fn to_edge_list(&self) -> Vec<(usize, usize)> {
            self.graph.to_edge_list()
        }

        fn neighbors(&self, u: usize) -> Vec<usize> {
            self.graph.neighbors(u).into_iter().collect()
        }

        fn local_comp(&mut self, u: usize) {
            self.graph.local_comp(u);
        }

        fn pivot(&mut self, u: usize, v: usize) {
            self.graph.pivot(u, v);
        }
    }
}
