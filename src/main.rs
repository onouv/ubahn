mod graph;
mod ubahn;

fn main() {
    println!("Hello, world!");

    let ubahn = ubahn::Grid::new(); 

    let s2 = ubahn.find_station("Kottbusser Tor").unwrap();
    let s1 = ubahn.find_station("Uhlandstr.").unwrap();
    ubahn.connect(s1, s2);
    
    let s3 = ubahn.find_station("Zoologischer Garten").unwrap();
    let s4 = ubahn.find_station("Hallesches Tor").unwrap();
    ubahn.connect(s3, s4);

}
