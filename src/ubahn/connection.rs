use crate::ubahn::{lines::Line, station::Station};

#[derive(Debug)]
pub struct Connection {
    id: u64,
    stations: Vec<Connectors>
}

#[derive(Debug)]
pub struct Connectors {
    station: Station,
    line: Line
}