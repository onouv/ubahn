use super::{Station, lines::Line};
use crate::{graph::Graph, ubahn::Connection};
use lazy_static::lazy_static;
use std::{collections::HashMap, fmt::{Display, Error}};

type DAG = Graph<u32, &'static Station, Line>;

#[derive(Debug)]
pub struct Grid {
    net: DAG,
}

impl Grid {
    pub fn new() -> Self {
        let mut grid = Self { net: Graph::new() };
        grid.load_stations(&STATIONS);
        grid.load_u1();
        grid.load_u2();
        grid.load_u3();

        println!("{}", grid);

        grid
    }

    pub fn find_station(&self, name: &str) -> Option<&'static Station> {
        STATIONS.get(name).map(|v| &**v)
    }

    pub fn connect(&self, from: &Station, to: &Station) -> super::Connection {
        println!("Finding connection from {} to {} ...", from.name(), to.name());

        // TODO: apply breadth first search algorithm to find shortest path

        Connection::default()
    }

    fn add_connection(&mut self, from: &Station, to: &Station, line: Line) {
        self.net.add_edge(from.id(), to.id(), line);
    }

    fn load_stations(&mut self, stations: &HashMap<&'static str, &'static Station>) {
        for s in stations {
            self.net.add_node(s.1.id(), s.1);
        }
    }

    fn load_u1(&mut self) {
        self.add_connection(&UHLAND_STR, &KURFUERSTEN_DAMM, Line::U1);
        self.add_connection(&KURFUERSTEN_DAMM, &WITTENBERG_PLATZ, Line::U1);
        self.add_connection(&WITTENBERG_PLATZ, &NOLLENDORF_PLATZ, Line::U1);
        self.add_connection(&NOLLENDORF_PLATZ, &KURFUERSTEN_STR, Line::U1);
        self.add_connection(&KURFUERSTEN_STR, &GLEISDREIECK, Line::U1);
        self.add_connection(&GLEISDREIECK, &MOECKERN_BRUECKE, Line::U1);
        self.add_connection(&MOECKERN_BRUECKE, &HALLESCHES_TOR, Line::U1);
        self.add_connection(&HALLESCHES_TOR, &PRINZEN_STR, Line::U1);
        self.add_connection(&PRINZEN_STR, &KOTTBUSSER_TOR, Line::U1);
        self.add_connection(&KOTTBUSSER_TOR, &GOERLITZER_BHF, Line::U1);
        self.add_connection(&GOERLITZER_BHF, &SCHLESISCHES_TOR, Line::U1);
        self.add_connection(&SCHLESISCHES_TOR, &WARSCHAUER_STR, Line::U1);
    }

    fn load_u2(&mut self) {
        self.add_connection(&ZOO, &WITTENBERG_PLATZ, Line::U2);
        self.add_connection(&WITTENBERG_PLATZ, &NOLLENDORF_PLATZ, Line::U2);
        self.add_connection(&NOLLENDORF_PLATZ, &BUELOW_STR, Line::U2);
        self.add_connection(&BUELOW_STR, &GLEISDREIECK, Line::U2);
    }

    fn load_u3(&mut self) {
        self.add_connection(&WITTENBERG_PLATZ, &NOLLENDORF_PLATZ, Line::U3);
        self.add_connection(&NOLLENDORF_PLATZ, &KURFUERSTEN_STR, Line::U3);
        self.add_connection(&KURFUERSTEN_STR, &GLEISDREIECK, Line::U3);
        self.add_connection(&GLEISDREIECK, &MOECKERN_BRUECKE, Line::U3);
        self.add_connection(&MOECKERN_BRUECKE, &HALLESCHES_TOR, Line::U3);
        self.add_connection(&HALLESCHES_TOR, &PRINZEN_STR, Line::U3);
        self.add_connection(&PRINZEN_STR, &KOTTBUSSER_TOR, Line::U3);
        self.add_connection(&KOTTBUSSER_TOR, &GOERLITZER_BHF, Line::U3);
        self.add_connection(&GOERLITZER_BHF, &SCHLESISCHES_TOR, Line::U3);
        self.add_connection(&SCHLESISCHES_TOR, &WARSCHAUER_STR, Line::U3);

    }
}

impl Display for Grid {
   fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
       write!(f, "net: {}", self.net)
   } 
}

// ALL stations in the BVG
lazy_static! {
    static ref UHLAND_STR: Station = Station::new(1, "Uhlandstr.");
    static ref KURFUERSTEN_DAMM: Station = Station::new(2, "Kurfuerstendamm");
    static ref WITTENBERG_PLATZ: Station = Station::new(3, "Wittenbergplatz");
    static ref NOLLENDORF_PLATZ: Station = Station::new(4, "Nollendorfplatz");
    static ref KURFUERSTEN_STR: Station = Station::new(5, "Kurfuerstenstr.");
    static ref GLEISDREIECK: Station = Station::new(6, "Gleisdreieck");
    static ref MOECKERN_BRUECKE: Station = Station::new(7, "Moeckernbruecke");
    static ref HALLESCHES_TOR: Station = Station::new(8, "Hallesches Tor");
    static ref PRINZEN_STR: Station = Station::new(9, "Prinzenstr.");
    static ref KOTTBUSSER_TOR: Station = Station::new(10, "Kottbusser Tor");
    static ref GOERLITZER_BHF: Station = Station::new(11, "Goerlitzer Bahnhof");
    static ref SCHLESISCHES_TOR: Station = Station::new(12, "Schlesisches Tor");
    static ref WARSCHAUER_STR: Station = Station::new(13, "Warschauer Str.");
    static ref ZOO: Station = Station::new(23, "Zoologischer Garten");
    static ref BUELOW_STR: Station = Station::new(24, "Buelowstr.");

    // A map of all stations in Berlin searchable by their name
    static ref STATIONS: HashMap<&'static str, &'static Station> = index_stations();
}

fn index_stations() -> HashMap<&'static str, &'static Station> {
    let mut stations: HashMap<&'static str, &'static Station> = HashMap::new();

    stations.insert(UHLAND_STR.name(), &UHLAND_STR);
    stations.insert(KURFUERSTEN_DAMM.name(), &KURFUERSTEN_DAMM);
    stations.insert(WITTENBERG_PLATZ.name(), &WITTENBERG_PLATZ);
    stations.insert(NOLLENDORF_PLATZ.name(), &NOLLENDORF_PLATZ);
    stations.insert(KURFUERSTEN_STR.name(), &KURFUERSTEN_STR);
    stations.insert(GLEISDREIECK.name(), &GLEISDREIECK);
    stations.insert(MOECKERN_BRUECKE.name(), &MOECKERN_BRUECKE);
    stations.insert(HALLESCHES_TOR.name(), &HALLESCHES_TOR);
    stations.insert(PRINZEN_STR.name(), &PRINZEN_STR);
    stations.insert(KOTTBUSSER_TOR.name(), &KOTTBUSSER_TOR);
    stations.insert(GOERLITZER_BHF.name(), &GOERLITZER_BHF);
    stations.insert(SCHLESISCHES_TOR.name(), &SCHLESISCHES_TOR);
    stations.insert(WARSCHAUER_STR.name(), &WARSCHAUER_STR);
    stations.insert(ZOO.name(), &ZOO);
    stations.insert(BUELOW_STR.name(), &BUELOW_STR);

    stations
}
