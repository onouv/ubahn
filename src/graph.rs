use std::{collections::HashMap, fmt::{Debug, Display, Result}, hash::Hash, str::FromStr};

#[derive(Debug)]
pub struct Graph<NId, N = (), E = ()> 
where 
    NId: Eq + Hash + Display,
    N: Hash {

    nodes: HashMap<NId, N>,
    neighbors: HashMap<NId, Vec<(NId, E)>>,
}

impl<NId, N,E> Graph<NId, N, E> 
where 
    NId: Eq + Hash + Display,
    N: Hash + Display
    {

    pub fn new() -> Self {
        Self {
            nodes: HashMap:: new(),
            neighbors: HashMap::new(),
        }
    }

    pub fn add_node(&mut self, node_id: NId, node: N ) {
        self.nodes.insert(node_id, node);
    }

    pub fn add_edge(&mut self, from: NId, to: NId, edge: E) {
        let entry = self.neighbors.entry(from).or_default();
        entry.push((to, edge));
    }
    
    pub fn get_neighbors_of(&self, node: &NId) -> Option<&Vec<(NId, E)>> {
        self.neighbors.get(node)
    } 
}


impl<NId, N, E> Display for Graph<NId, N, E> 
where 
    NId: Eq + Hash + Display,
    N: Hash + Display,
    E: Debug {

    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result {
        let mut nds = String::new();
        for (n_id, n) in self.nodes.iter() {
            nds.push_str(format!("\n\t({}, {})", n_id, n).as_str());
        }

        let mut adj = String::new();
        for (from_id, adjacenies) in self.neighbors.iter() {
            let mut nghbrs = String::from_str("[").unwrap();
            for (n_id, line) in adjacenies {
                nghbrs.push_str(format!("({}, {:?})", n_id, line).as_str());
            }
            nghbrs.push(']');
            adj.push_str(format!("\n\t(from: {}, to: {})", from_id, nghbrs).as_str());
        } 

        write!(f, "{{\n\tnodes: [\n{}\n\t],\n\tneighbors: [\n{}\n\t]\n}}", nds, adj)
    } 
}