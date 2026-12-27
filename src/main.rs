use std::collections::HashMap;
use std::io;

fn main() {
    let nota: Option<f64> = Some(8.5);

    match nota {
        Some(valor) => print!("nota encontrada: {}", valor),
        None => print!("nota nao encontrada"),
    }
}
