use std::io::{self, Write};

pub fn read_source_destination_paths() -> (String, String) {
    let source = prompt("Inserisci il percorso della cartella da copiare: ");
    let destination = prompt("Inserisci il percorso di destinazione: ");
    (source, destination)
}

fn prompt(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
