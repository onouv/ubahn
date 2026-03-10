use std::fmt::{Display, Result};

#[derive(Hash, Eq, PartialEq, Clone, Debug)]
pub struct Station {
    id: u32,
    name: &'static str 
}


impl Station {
    pub fn new(id: u32, name: &'static str) -> Self {
        Self {
            id,
            name
        }
    }
    
    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn name(&self) -> &'static str {
        self.name
    } 
}

impl Display for Station {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result {
        write!(f, "id: {}, name: {}", self.id, self.name)
    }
}