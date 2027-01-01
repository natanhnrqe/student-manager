use std::collections::HashMap;
use std::io;

fn main() {
    let v = vec![1, 2, 3];
    let result: Vec<i32> = v
        .iter()
        .map(|n| {
            println!("Passou aqui {n}");
            n * 2
        })
        .collect();
}
