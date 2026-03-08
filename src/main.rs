mod graph;
mod ubahn;

fn main() {
    println!("Hello, world!");

    let ubahn = ubahn::Grid::new(); 

    let s1 = ubahn.find_station("Uhlandstr.").unwrap();
        let s2 = ubahn.find_station("Kottbusser Tor").unwrap();

    match ubahn.connect(&s1, &s2) {
        Ok(c) => {
            println!("{} -> {}", c.0.name(), c.1.name());
        },
        _ => {
            println!("No connection");
    }

}

}