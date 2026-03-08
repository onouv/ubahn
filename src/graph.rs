use std::{collections::HashMap, hash::Hash};

pub struct Graph<NId, N = (), E = ()> {
    nodes: HashMap<NId, N>,
    adjacencies: HashMap<NId, Vec<(NId, E)>>,
}

impl<NId, N,E> Graph<NId, N, E> 
where 
    NId: Eq + Hash,
    N: Hash
    {

    pub fn new() -> Self {
        Self {
            nodes: HashMap:: new(),
            adjacencies: HashMap::new(),
        }
    }

    pub fn add_node(&mut self, node_id: NId, node: N ) {
        self.nodes.insert(node_id, node);
    }

    pub fn add_edge(&mut self, from: NId, to: NId, edge: E) {
        let entry = self.adjacencies.entry(from).or_default();
        entry.push((to, edge));
    }
    
    pub fn get_node(&self, node_id: NId) -> Option<&N> {

        self.nodes.get(&node_id)
        
    }
    
    //pub fn neighbors(&self, node: NId) -> Vec<NId> {
    //}
}