use std::io;

fn main() {

    let mut nome = String::new();
    let mut idade = String::new();
    let mut media = String::new();

    println!("Digite seu nome: ");

    io::stdin().read_line(&mut nome).unwrap();

    let nome_limpo = nome.trim();

    println!("Digite sua idade: ");

    io::stdin().read_line(&mut idade).unwrap();

    println!("Digite a sua Media: ");

    io::stdin().read_line(&mut media).unwrap();

    println!("Seu nome: {nome_limpo}
Sua Idade: {idade}
Sua Media: {media:.2}");

}
