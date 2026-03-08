use crate::ubahn::{lines::Line, station::Station};

pub struct Connection {
    id: u64,
    stations: Vec<Connectors>
}

pub struct Connectors {
    station: Station,
    line: Line
}