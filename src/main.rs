mod graph;
mod ubahn;

fn main() {
    println!("Hello, world!");

    let ubahn = ubahn::Grid::new(); 

    let s2 = ubahn.find_station("Kottbusser Tor").unwrap();

    let s1 = ubahn.find_station("Uhlandstr.").unwrap();
    match ubahn.connect(s1, s2) {
        Ok(c) => {
            println!("{:?}", c);
        },
        _ => {
            println!("No connection");
    }

}

}